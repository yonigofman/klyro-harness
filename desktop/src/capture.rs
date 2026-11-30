//! Development-only review frames: the real application windows, rendered by
//! the platform's own renderer and saved as PNGs.
//!
//! It runs inside the ordinary application loop, so a frame is the same thing
//! an owner sees on screen, never a mock-up. Build it explicitly:
//!
//! ```text
//! cargo run --manifest-path desktop/Cargo.toml --offline --features capture \
//!   -- --capture docs/reviews/phase-01-1
//! ```
//!
//! Ordinary and release builds exclude this module.
use crate::app;
use crate::ui;
use crate::workspace::Workspace;
use gpui_kit::component::ThemeMode;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Bounds, Entity, Pixels, Size, TitlebarOptions,
    Window, WindowBounds, WindowOptions, px, size,
};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Duration;

const WORKSPACE: Size<Pixels> = Size {
    width: px(1120.),
    height: px(720.),
};
const COMPACT: Size<Pixels> = Size {
    width: px(800.),
    height: px(480.),
};

/// Renders every review frame into `dir`, then quits.
pub fn run(dir: PathBuf) {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            app::init(cx);
            let dir = dir.clone();
            std::fs::create_dir_all(&dir).expect("the capture directory can be created");
            let (window, workspace) = open(WORKSPACE, false, cx);
            cx.spawn(async move |cx: &mut AsyncApp| {
                let shots = Shots { dir };
                if let Err(error) = shots.all(window, workspace, cx).await {
                    eprintln!("capture failed: {error}");
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
            cx.activate(false);
        });
}

struct Shots {
    dir: PathBuf,
}

impl Shots {
    async fn all(
        &self,
        window: AnyWindowHandle,
        workspace: Entity<Workspace>,
        cx: &mut AsyncApp,
    ) -> Result<(), Box<dyn Error>> {
        settle(cx).await;

        // The session sidebar: a pinned band above the recency groups.
        cx.update(|cx| {
            workspace.update(cx, |shell, cx| {
                let order = shell.sessions().order("", std::time::SystemTime::now());
                if let Some(id) = order.get(1).copied() {
                    shell.toggle_pin(id, cx);
                }
            })
        });
        self.shot(window, "sessions-grouped", cx).await?;

        // The same workspace in the light appearance.
        cx.update(|cx| ui::apply_mode(ThemeMode::Light, cx));
        self.shot(window, "sessions-light", cx).await?;
        cx.update(|cx| ui::apply_mode(ThemeMode::Dark, cx));

        // The transcript: a Markdown finding with its recorded reads open.
        cx.update(|cx| {
            workspace.update(cx, |shell, cx| {
                shell.expand_tool_calls(cx);
            })
        });
        self.shot(window, "conversation-evidence", cx).await?;

        // A complete exchange: the person's prompt and the reply it drew,
        // with the actions that act on that reply.
        cx.update(|cx| {
            workspace.update(cx, |shell, cx| {
                shell.seed_turn("Is the failing replica in the endpoints?", cx)
            })
        });
        self.shot(window, "conversation-turn", cx).await?;

        // The command palette over the workspace.
        // The palette is a modal layer, so it is driven through the
        // workspace rather than through the focused element's key path.
        let palette = |cx: &mut AsyncApp| {
            cx.update(|cx| {
                window
                    .update(cx, |_, window, cx| {
                        workspace.update(cx, |shell, cx| {
                            shell.toggle_palette(&crate::actions::ToggleCommands, window, cx)
                        })
                    })
                    .ok();
            });
        };
        palette(cx);
        self.shot(window, "command-palette", cx).await?;
        palette(cx);
        settle(cx).await;

        // Deleting names the session and its consequence before it happens.
        cx.update(|cx| {
            window
                .update(cx, |_, window, cx| {
                    workspace.update(cx, |shell, cx| {
                        if let Some(active) = shell.sessions().active_id() {
                            shell.confirm_delete(active, window, cx);
                        }
                    })
                })
                .ok();
        });
        self.shot(window, "delete-confirmation", cx).await?;

        // An empty workspace and a fresh session.
        let (empty_window, empty) = cx.update(|cx| open(WORKSPACE, true, cx));
        settle(cx).await;
        self.shot(empty_window, "empty-workspace", cx).await?;
        cx.update(|cx| {
            empty_window
                .update(cx, |_, window, cx| {
                    empty.update(cx, |shell, cx| {
                        shell.new_session(&crate::actions::NewSession, window, cx)
                    })
                })
                .ok();
        });
        self.shot(empty_window, "new-session", cx).await?;

        // Capture the actual signed-out composer with one sample staged. The
        // capture profile is in memory and never opens a browser or sends a turn.
        let previous = cx.update(|cx| {
            empty_window.update(cx, |_, window, cx| {
                empty
                    .read(cx)
                    .active_composer()
                    .clone()
                    .update(cx, |composer, cx| {
                        let previous = composer.draft(cx);
                        let mut chat = previous.clone();
                        let item = crate::fixtures::FIXTURES[0].clone();
                        chat.provider = crate::providers::Provider::ChatGpt;
                        chat.text = format!("Why is @{} waiting?", item.name);
                        let start = "Why is ".len();
                        chat.context = vec![crate::context::ContextMention {
                            range: start..start + 1 + item.name.len(),
                            item,
                        }];
                        composer.restore(&chat, window, cx);
                        previous
                    })
            })
        })?;
        self.shot(empty_window, "chatgpt-context", cx).await?;
        cx.update(|cx| {
            empty_window.update(cx, |_, window, cx| {
                empty
                    .read(cx)
                    .active_composer()
                    .clone()
                    .update(cx, |composer, cx| composer.restore(&previous, window, cx));
            })
        })?;

        // Use the same typed draft restoration and Enter action as a duplicated session.
        let item = crate::fixtures::FIXTURES[0].clone();
        let label = format!("@{}", item.name);
        cx.update(|cx| {
            empty_window.update(cx, |_, window, cx| {
                let composer = empty.read(cx).active_composer().clone();
                composer.update(cx, |composer, cx| {
                    let mut draft = composer.draft(cx);
                    draft.text =
                        format!("{label} has a problem. Which replica failed its readiness check?");
                    draft.context = vec![crate::context::ContextMention {
                        range: 0..label.len(),
                        item,
                    }];
                    composer.restore(&draft, window, cx);
                    composer.focus(window, cx);
                });
            })
        })?;
        self.shot(empty_window, "inline-mention-draft", cx).await?;
        cx.update(|cx| {
            empty_window.update(cx, |_, window, cx| {
                window.dispatch_action(
                    Box::new(gpui_kit::component::input::Enter {
                        secondary: false,
                        shift: false,
                    }),
                    cx,
                );
            })
        })?;
        cx.background_executor().timer(Duration::from_secs(3)).await;
        self.shot(empty_window, "inline-mention-sent", cx).await?;
        cx.update(|cx| empty.update(cx, |workspace, cx| workspace.toggle_run_activity(0, cx)));
        self.shot(empty_window, "run-activity", cx).await?;
        cx.update(|cx| {
            empty.update(cx, |workspace, cx| {
                workspace.toggle_run_activity(0, cx);
                let Some(session) = workspace.sessions().active_id() else {
                    return;
                };
                workspace.inspect_replica(
                    &crate::workspace::ReplicaIntent {
                        session,
                        turn: 0,
                        revision: 2,
                        table: "pods".into(),
                        pod: "checkout-api-9db2",
                    },
                    cx,
                );
            })
        });
        self.shot(empty_window, "replica-inspector", cx).await?;
        cx.update(|cx| ui::apply_mode(ThemeMode::Light, cx));
        self.shot(empty_window, "replica-inspector-light", cx)
            .await?;
        cx.update(|cx| ui::apply_mode(ThemeMode::Dark, cx));

        let (rollout_window, rollout) = cx.update(|cx| open(WORKSPACE, true, cx));
        cx.update(|cx| {
            rollout_window.update(cx, |_, window, cx| {
                rollout.update(cx, |shell, cx| {
                    shell.new_session(&crate::actions::NewSession, window, cx);
                    shell.preview_kubernetes(window, cx);
                })
            })
        })?;
        self.shot(rollout_window, "kubernetes-rollout-sample", cx)
            .await?;
        cx.update(|cx| ui::apply_mode(ThemeMode::Light, cx));
        self.shot(rollout_window, "kubernetes-rollout-sample-light", cx)
            .await?;
        cx.update(|cx| ui::apply_mode(ThemeMode::Dark, cx));

        let (investigation_window, investigation) =
            cx.update(|cx| open(size(px(1120.), px(920.)), true, cx));
        cx.update(|cx| {
            investigation_window.update(cx, |_, window, cx| {
                investigation.update(cx, |shell, cx| {
                    shell.new_session(&crate::actions::NewSession, window, cx);
                    shell.seed_recorded_investigation(cx);
                })
            })
        })?;
        self.shot(investigation_window, "investigation-recorded", cx)
            .await?;

        cx.update(|cx| {
            investigation.update(cx, |shell, cx| shell.expand_recorded_investigation(cx))
        });
        self.shot(investigation_window, "investigation-expanded", cx)
            .await?;

        // The collapsed rail at the minimum window size.
        let (compact, _) = cx.update(|cx| open(COMPACT, false, cx));
        settle(cx).await;
        self.shot(compact, "compact-rail", cx).await?;

        let (setup_window, setup) = cx.update(|cx| open(COMPACT, true, cx));
        cx.update(|cx| {
            setup_window.update(cx, |_, window, cx| {
                setup.update(cx, |shell, cx| {
                    shell.new_session(&crate::actions::NewSession, window, cx);
                    shell.toggle_kubernetes(window, cx);
                })
            })
        })?;
        self.shot(setup_window, "kubernetes-setup-compact", cx)
            .await?;

        // The settings window and the development gallery.
        cx.update(crate::settings::open);
        settle(cx).await;
        let settings = cx.update(|cx| cx.windows().last().copied());
        if let Some(settings) = settings {
            self.shot(settings, "settings-appearance", cx).await?;
        }
        cx.update(crate::gallery::open);
        settle(cx).await;
        let gallery = cx.update(|cx| cx.windows().last().copied());
        if let Some(gallery) = gallery {
            self.shot(gallery, "component-gallery", cx).await?;
        }
        Ok(())
    }

    async fn shot(
        &self,
        window: AnyWindowHandle,
        name: &str,
        cx: &mut AsyncApp,
    ) -> Result<(), Box<dyn Error>> {
        // An inactive window is not redrawn by the display link, so the frame
        // is laid out and painted here. An overlay mounts on the frame after
        // the one that opened it, so several passes run before the read back.
        for _ in 0..3 {
            settle(cx).await;
            cx.update(|cx| {
                window
                    .update(cx, |_, window, cx| {
                        window.refresh();
                        window.draw(cx).clear(cx);
                    })
                    .ok();
            });
        }
        let frame = cx.update(|cx| window.update(cx, |_, window, _| window.render_to_image()))?;
        write(&self.dir, name, frame?)
    }
}

fn write(dir: &Path, name: &str, frame: image::RgbaImage) -> Result<(), Box<dyn Error>> {
    let path = dir.join(format!("{name}.png"));
    frame.save(&path)?;
    println!("captured {}", path.display());
    Ok(())
}

/// Waits for the window to lay out and paint the pending state.
async fn settle(cx: &mut AsyncApp) {
    cx.background_executor()
        .timer(Duration::from_millis(120))
        .await;
}

fn open(bounds: Size<Pixels>, empty: bool, cx: &mut App) -> (AnyWindowHandle, Entity<Workspace>) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, bounds, cx))),
        window_min_size: Some(size(px(800.), px(480.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Klyro".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let (window, workspace) = gpui_kit::open_window(options, cx, |window: &mut Window, cx| {
        cx.new(|cx| Workspace::launch(empty, window, cx))
    })
    .expect("open a capture window");
    (window, workspace)
}
