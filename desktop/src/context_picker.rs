use crate::actions::{NextAttachmentType, PreviousAttachmentType};
use crate::context::{ContextKind, ContextRef, LiveCatalog};
use crate::fixtures::FIXTURES;
use crate::ui;
use gpui_kit::{
    assets::IconName as Glyph,
    component::{
        ActiveTheme, Icon, Sizable,
        button::{Button, ButtonVariants},
        command::{Command, CommandGroup, CommandItem, CommandState},
        h_flex,
        popover::Popover,
        tab::{Tab, TabBar},
        v_flex,
    },
    prelude::*,
    *,
};
use std::{sync::Arc, time::Duration};

pub fn glyph(kind: ContextKind) -> Glyph {
    match kind {
        ContextKind::File => Glyph::FileText,
        ContextKind::Resource => Glyph::Box,
        ContextKind::Log => Glyph::Logs,
        ContextKind::Metric => Glyph::Activity,
    }
}
const CATEGORIES: &[(&str, Option<ContextKind>)] = &[
    ("All", None),
    ("Files", Some(ContextKind::File)),
    ("Resources", Some(ContextKind::Resource)),
    ("Logs", Some(ContextKind::Log)),
    ("Metrics", Some(ContextKind::Metric)),
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Catalog {
    Idle,
    Loading,
    Ready,
    Failed,
}

pub enum PickerEvent {
    Picked { item: ContextRef, mention: bool },
    Dismissed,
}

/// One instance per draft. The Kit command owns search, focus and list navigation.
pub struct ContextPicker {
    command: Entity<CommandState>,
    open: bool,
    mention: bool,
    category_index: usize,
    selected: Vec<ContextRef>,
    recent: Vec<ContextRef>,
    recent_at_open: Vec<ContextRef>,
    catalog: Catalog,
    live: Option<Arc<LiveCatalog>>,
    fail_first_read: bool,
}
impl EventEmitter<PickerEvent> for ContextPicker {}
impl ContextPicker {
    pub fn new(fail_first_read: bool, w: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            command: cx.new(|cx| CommandState::new(w, cx)),
            open: false,
            mention: false,
            category_index: 0,
            selected: vec![],
            recent: vec![],
            recent_at_open: vec![],
            catalog: Catalog::Idle,
            live: None,
            fail_first_read,
        }
    }
    pub fn selected(&self) -> &[ContextRef] {
        &self.selected
    }
    /// Replaces the staged references, as when a duplicated session adopts the
    /// original's draft.
    pub fn set_selected(&mut self, items: Vec<ContextRef>, cx: &mut Context<Self>) {
        if self.selected != items {
            self.selected = items;
            cx.notify();
        }
    }
    pub fn set_live_catalog(&mut self, live: Option<Arc<LiveCatalog>>, cx: &mut Context<Self>) {
        if self.live != live {
            self.live = live;
            cx.notify();
        }
    }

    pub fn live_catalog(&self) -> Option<Arc<LiveCatalog>> {
        self.live.clone()
    }

    pub fn has_live_catalog(&self) -> bool {
        self.live.is_some()
    }

    pub fn contains_live(&self, item: &ContextRef) -> bool {
        self.live
            .as_ref()
            .is_some_and(|catalog| catalog.entries.contains(item))
    }

    pub fn show(
        &mut self,
        category: Option<ContextKind>,
        query: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open {
            self.recent_at_open.clone_from(&self.recent);
        }
        self.mention = category == Some(ContextKind::Resource);
        self.category_index = CATEGORIES
            .iter()
            .position(|(_, kind)| *kind == category)
            .unwrap_or(0);
        self.open = true;
        self.command
            .update(cx, |cmd, cx| cmd.set_query(query.to_owned(), w, cx));
        if self.live.is_none() && self.catalog == Catalog::Idle {
            self.load(cx);
        }
        cx.notify();
    }
    fn load(&mut self, cx: &mut Context<Self>) {
        self.catalog = Catalog::Loading;
        let fail = std::mem::take(&mut self.fail_first_read);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(140))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.catalog = if fail {
                    Catalog::Failed
                } else {
                    Catalog::Ready
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub fn hide(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }
    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.hide(cx);
        cx.emit(PickerEvent::Dismissed);
    }
    fn confirm(&mut self, item: ContextRef, cx: &mut Context<Self>) {
        if self.mention || !self.selected.contains(&item) {
            self.recent.retain(|other| other.id != item.id);
            self.recent.insert(0, item.clone());
            self.recent.truncate(5);
        }
        cx.emit(PickerEvent::Picked {
            item,
            mention: self.mention,
        });
    }
    fn groups(&self) -> Vec<(&'static str, Vec<ContextRef>)> {
        let mut groups = [
            ("Recent", vec![]),
            ("Suggested", vec![]),
            (
                if self.live.is_some() {
                    "Kubernetes resources"
                } else {
                    "More context"
                },
                vec![],
            ),
        ];
        let category = CATEGORIES[self.category_index].1;
        let accepts = |item: &ContextRef| category.is_none_or(|kind| kind == item.kind);
        let entries = self
            .live
            .as_ref()
            .map_or(FIXTURES, |catalog| catalog.entries.as_slice());
        groups[0].1.extend(
            self.recent_at_open
                .iter()
                .filter(|r| accepts(r) && entries.contains(r))
                .cloned(),
        );
        for (index, r) in entries.iter().enumerate() {
            if accepts(r) && !self.recent_at_open.contains(r) {
                groups[if self.live.is_none() && index < 4 {
                    1
                } else {
                    2
                }]
                .1
                .push(r.clone());
            }
        }
        groups
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .collect()
    }
    fn item(&self, r: &ContextRef) -> CommandItem {
        let checked = self.selected.contains(r);
        let r = r.clone();
        CommandItem::new()
            .label(r.name.to_string())
            .keywords([
                r.resource_type.to_string(),
                r.namespace.to_string(),
                r.source.to_string(),
            ])
            .checked(checked)
            .child(move |_, cx| {
                let id = r.id.to_string();
                h_flex()
                    .id(SharedString::from(id.clone()))
                    .debug_selector(move || id.clone())
                    .w_full()
                    .gap_2()
                    .child(
                        Icon::new(glyph(r.kind))
                            .small()
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(ui::CODE_SIZE))
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .child(r.name.to_string()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(ui::CAPTION_SIZE))
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!(
                                        "{}  ·  {}  /  {}",
                                        r.resource_type, r.source, r.namespace
                                    )),
                            ),
                    )
            })
    }
    fn select_category(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.category_index = index;
        self.command.focus_handle(cx).focus(w, cx);
        cx.notify();
    }

    fn panel(&self, w: &Window, cx: &Context<Self>) -> Div {
        let tabs = TabBar::new("context-categories")
            .underline()
            .small()
            .selected_index(self.category_index)
            .children(CATEGORIES.iter().map(|(name, _)| {
                Tab::new().aria_label(*name).child(
                    div()
                        .debug_selector(move || format!("context-tab-{name}"))
                        .child(*name),
                )
            }))
            .on_click(cx.listener(|this, index: &usize, w, cx| {
                this.select_category(*index, w, cx);
            }));
        let mut panel = v_flex()
            .debug_selector(|| "context-panel".into())
            .key_context("ContextPicker")
            .on_action(cx.listener(|this, _: &PreviousAttachmentType, w, cx| {
                this.select_category(
                    (this.category_index + CATEGORIES.len() - 1) % CATEGORIES.len(),
                    w,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &NextAttachmentType, w, cx| {
                this.select_category((this.category_index + 1) % CATEGORIES.len(), w, cx);
            }))
            .capture_action(
                cx.listener(|this, _: &gpui_kit::base::actions::Cancel, _, cx| {
                    this.dismiss(cx);
                    cx.stop_propagation();
                }),
            )
            .w(px(
                if w.viewport_size().width < px(ui::COMPACT_BREAKPOINT) {
                    356.
                } else {
                    420.
                },
            ))
            .gap_1()
            .child(
                h_flex()
                    .px_2()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Attach context"),
                    )
                    .child(
                        ui::caption(
                            self.live.as_ref().map_or_else(
                                || "Sample catalog".to_owned(),
                                |catalog| {
                                    format!(
                                        "{} / {}",
                                        catalog.scope.context, catalog.scope.namespace
                                    )
                                },
                            ),
                            cx,
                        )
                        .truncate(),
                    ),
            )
            .child(tabs);
        let status = if self.live.is_some() {
            Catalog::Ready
        } else {
            self.catalog
        };
        let owner = cx.weak_entity();
        let mut command = Command::new(&self.command)
            .small()
            .bordered(false)
            .placeholder("Search resources, files, logs…")
            .max_h(px(if w.viewport_size().height < px(580.) {
                156.
            } else {
                224.
            }))
            .empty(|_, _, cx| {
                div()
                    .debug_selector(|| "context-empty".into())
                    .p_3()
                    .child(ui::caption("No matching context", cx))
            })
            .on_cancel(move |_, cx| {
                let _ = owner.update(cx, |this, cx| this.dismiss(cx));
            });
        let groups = self.groups();
        if status == Catalog::Ready {
            for (label, items) in &groups {
                command = command.group(
                    CommandGroup::new()
                        .label(*label)
                        .items(items.iter().map(|r| self.item(r))),
                );
            }
            let owner = cx.weak_entity();
            command = command.on_confirm(move |index, _, cx| {
                if let Some(r) = groups
                    .get(index.section)
                    .and_then(|(_, rows)| rows.get(index.row))
                {
                    let _ = owner.update(cx, |this, cx| this.confirm(r.clone(), cx));
                }
            });
        } else {
            command = command.empty(|_, _, _| div());
        }
        panel = panel.child(command);
        if let Some(catalog) = self.live.as_ref() {
            if catalog.partial {
                panel = panel.child(ui::caption("Showing the first page of live resources.", cx));
            }
            if catalog.pods_unavailable {
                panel = panel.child(ui::caption("Pod names could not be loaded.", cx));
            }
        }
        if self.live.is_none() && status == Catalog::Ready {
            panel = panel.child(div().px_2().child(ui::caption(
                "Open Kubernetes evidence to connect a live namespace.",
                cx,
            )));
        }
        match status {
            Catalog::Loading => {
                panel = panel.child(
                    h_flex()
                        .gap_2()
                        .p_2()
                        .child(gpui_kit::component::spinner::Spinner::new().small())
                        .child(ui::caption("Reading sample catalog…", cx)),
                )
            }
            Catalog::Failed => {
                panel = panel.child(
                    h_flex()
                        .p_2()
                        .justify_between()
                        .debug_selector(|| "context-failed".into())
                        .child(ui::caption("Sample catalog unavailable", cx))
                        .child(
                            Button::new("retry-catalog")
                                .small()
                                .label("Retry")
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.command.read(cx).focus_handle(cx).focus(w, cx);
                                    this.load(cx)
                                })),
                        ),
                )
            }
            _ => {}
        }
        panel.child(
            h_flex()
                .px_2()
                .pt_2()
                .border_t_1()
                .border_color(cx.theme().border)
                .justify_between()
                .child(ui::caption(
                    if self.mention {
                        "←→ types  ·  ↑↓ rows  ·  Enter inserts"
                    } else {
                        "←→ types  ·  ↑↓ rows  ·  Enter toggles"
                    },
                    cx,
                ))
                .child(ui::caption(format!("{} attached", self.selected.len()), cx))
                .child(
                    Button::new("close-context")
                        .small()
                        .ghost()
                        .label("Done")
                        .tooltip("Close picker · Escape")
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss(cx))),
                ),
        )
    }
}
impl Render for ContextPicker {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.open.then(|| self.panel(w, cx));
        Popover::new("context-popup")
            .anchor(Anchor::BottomLeft)
            .offset(px(8.))
            .open(self.open)
            .track_focus(&self.command.focus_handle(cx))
            .trigger(
                Button::new("attach-context")
                    .small()
                    .ghost()
                    .icon(Glyph::Paperclip)
                    .label("Context")
                    .tooltip("Attach infrastructure context"),
            )
            .on_open_change(cx.listener(|this, open, w, cx| {
                if *open {
                    this.show(None, "", w, cx)
                } else {
                    this.hide(cx)
                }
            }))
            .children(panel)
    }
}
