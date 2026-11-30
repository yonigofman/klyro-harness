use crate::context::{ContextKind, ContextRef};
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
use std::time::Duration;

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
    Changed,
    Dismissed,
}

/// One instance per draft. The Kit command owns search, focus and list navigation.
pub struct ContextPicker {
    command: Entity<CommandState>,
    open: bool,
    category: Option<ContextKind>,
    selected: Vec<ContextRef>,
    recent: Vec<ContextRef>,
    recent_at_open: Vec<ContextRef>,
    catalog: Catalog,
    fail_first_read: bool,
}
impl EventEmitter<PickerEvent> for ContextPicker {}
impl ContextPicker {
    pub fn new(fail_first_read: bool, w: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            command: cx.new(|cx| CommandState::new(w, cx)),
            open: false,
            category: None,
            selected: vec![],
            recent: vec![],
            recent_at_open: vec![],
            catalog: Catalog::Idle,
            fail_first_read,
        }
    }
    pub fn selected(&self) -> &[ContextRef] {
        &self.selected
    }
    /// Replaces the staged references, as when a duplicated session adopts the
    /// original's draft.
    pub fn set_selected(&mut self, items: Vec<ContextRef>, cx: &mut Context<Self>) {
        self.selected = items;
        cx.notify();
    }
    pub fn take_selected(&mut self, cx: &mut Context<Self>) -> Vec<ContextRef> {
        cx.notify();
        std::mem::take(&mut self.selected)
    }
    pub fn remove(&mut self, id: &str, cx: &mut Context<Self>) {
        self.selected.retain(|item| item.id != id);
        cx.notify();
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
        self.category = category;
        self.open = true;
        self.command
            .update(cx, |cmd, cx| cmd.set_query(query.to_owned(), w, cx));
        if self.catalog == Catalog::Idle {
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
    fn toggle(&mut self, item: ContextRef, cx: &mut Context<Self>) {
        if self.selected.contains(&item) {
            self.remove(item.id, cx);
        } else {
            self.selected.push(item);
            self.recent.retain(|other| other.id != item.id);
            self.recent.insert(0, item);
            self.recent.truncate(5);
        }
        cx.emit(PickerEvent::Changed);
        cx.notify();
    }
    fn groups(&self) -> Vec<(&'static str, Vec<ContextRef>)> {
        let mut groups = [
            ("Recent", vec![]),
            ("Suggested", vec![]),
            ("More context", vec![]),
        ];
        let accepts = |item: &ContextRef| self.category.is_none_or(|kind| kind == item.kind);
        groups[0]
            .1
            .extend(self.recent_at_open.iter().filter(|r| accepts(r)).copied());
        for (index, r) in FIXTURES.iter().enumerate() {
            if accepts(r) && !self.recent_at_open.contains(r) {
                groups[if index < 4 { 1 } else { 2 }].1.push(*r);
            }
        }
        groups
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .collect()
    }
    fn item(&self, r: ContextRef) -> CommandItem {
        let checked = self.selected.contains(&r);
        CommandItem::new()
            .label(r.name)
            .keywords([r.resource_type, r.namespace, r.source])
            .checked(checked)
            .child(move |_, cx| {
                h_flex()
                    .id(r.id)
                    .debug_selector(move || r.id.to_string())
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
                                    .child(r.name),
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
    fn panel(&self, w: &Window, cx: &Context<Self>) -> Div {
        let index = CATEGORIES
            .iter()
            .position(|(_, kind)| *kind == self.category)
            .unwrap_or(0);
        let tabs = TabBar::new("context-categories")
            .underline()
            .small()
            .selected_index(index)
            .children(CATEGORIES.iter().map(|(name, _)| {
                Tab::new().aria_label(*name).child(
                    div()
                        .debug_selector(move || format!("context-tab-{name}"))
                        .child(*name),
                )
            }))
            .on_click(cx.listener(|this, index: &usize, w, cx| {
                this.category = CATEGORIES[*index].1;
                this.command.read(cx).focus_handle(cx).focus(w, cx);
                cx.notify();
            }));
        let mut panel = v_flex()
            .debug_selector(|| "context-panel".into())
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
                    .child(ui::caption("Mock catalog", cx)),
            )
            .child(tabs);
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
        if self.catalog == Catalog::Ready {
            for (label, items) in &groups {
                command = command.group(
                    CommandGroup::new()
                        .label(*label)
                        .items(items.iter().map(|r| self.item(*r))),
                );
            }
            let owner = cx.weak_entity();
            command = command.on_confirm(move |index, _, cx| {
                if let Some(&r) = groups
                    .get(index.section)
                    .and_then(|(_, rows)| rows.get(index.row))
                {
                    let _ = owner.update(cx, |this, cx| this.toggle(r, cx));
                }
            });
        } else {
            command = command.empty(|_, _, _| div());
        }
        panel = panel.child(command);
        match self.catalog {
            Catalog::Loading => {
                panel = panel.child(
                    h_flex()
                        .gap_2()
                        .p_2()
                        .child(gpui_kit::component::spinner::Spinner::new().small())
                        .child(ui::caption("Reading mock catalog…", cx)),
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
                .child(ui::caption("↑↓ navigate  ·  Enter toggles", cx))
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
                    .tooltip("Attach mock infrastructure context"),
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
