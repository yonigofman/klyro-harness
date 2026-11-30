//! The gallery window itself. Development builds only.
use crate::ui;
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    ActiveTheme, Disableable, Selectable, Sizable,
    alert::Alert,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputState, Textarea, TextareaState},
    label::Label,
    scroll::ScrollableElement,
    spinner::Spinner,
    switch::Switch,
    tag::Tag,
    v_flex,
};
use gpui_kit::{prelude::*, *};

struct OpenWindow(AnyWindowHandle);
impl Global for OpenWindow {}

pub fn open(cx: &mut App) {
    if let Some(OpenWindow(handle)) = cx.try_global::<OpenWindow>() {
        let handle = *handle;
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            return;
        }
        cx.remove_global::<OpenWindow>();
    }
    let bounds = Bounds::centered(None, size(px(900.), px(680.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(560.), px(420.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Klyro Components (development)".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    if let Ok((handle, _)) = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| Gallery::new(window, cx))
    }) {
        cx.set_global(OpenWindow(handle));
    }
}

struct Gallery {
    field: Entity<InputState>,
    prose: Entity<TextareaState>,
    checked: bool,
    switched: bool,
    scroll: ScrollHandle,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            field: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value("checkout-api")
                    .placeholder("Resource name")
            }),
            prose: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 4)
                    .placeholder("A prompt, as the composer takes it")
            }),
            checked: true,
            switched: false,
            scroll: ScrollHandle::new(),
        }
    }

    fn section(title: &'static str, body: impl IntoElement, cx: &App) -> impl IntoElement {
        v_flex()
            .gap_3()
            .pb_6()
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        Label::new(title)
                            .text_size(px(ui::RESULT_SIZE))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(div().h(px(1.)).w_full().bg(cx.theme().border)),
            )
            .child(body)
    }

    /// Every swatch resolves from the theme, so a token change shows here
    /// before it reaches a product surface.
    fn tokens(cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let swatches: [(&str, Hsla); 10] = [
            ("background", theme.background),
            ("sidebar", theme.sidebar),
            ("secondary", theme.secondary),
            ("popover", theme.popover),
            ("border", theme.border),
            ("primary", theme.primary),
            ("foreground", theme.foreground),
            ("muted", theme.muted_foreground),
            ("warning", theme.warning),
            ("danger", theme.danger),
        ];
        h_flex()
            .flex_wrap()
            .gap_3()
            .children(swatches.map(|(name, color)| {
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .w(px(84.))
                            .h(px(36.))
                            .rounded(cx.theme().radius)
                            .border_1()
                            .border_color(theme.border)
                            .bg(color),
                    )
                    .child(ui::caption(name, cx))
            }))
    }

    fn buttons(&self, cx: &Context<Self>) -> impl IntoElement {
        let row = |label: &'static str, build: fn(Button) -> Button| {
            h_flex()
                .gap_2()
                .items_center()
                .child(div().w(px(96.)).child(ui::caption(label, cx)))
                .child(
                    build(Button::new(SharedString::from(format!("{label}-rest")))).label("Rest"),
                )
                .child(
                    build(Button::new(SharedString::from(format!("{label}-selected"))))
                        .label("Selected")
                        .selected(true),
                )
                .child(
                    build(Button::new(SharedString::from(format!("{label}-disabled"))))
                        .label("Disabled")
                        .disabled(true),
                )
                .child(
                    build(Button::new(SharedString::from(format!("{label}-icon"))))
                        .icon(Glyph::SquarePen),
                )
        };
        v_flex()
            .gap_2()
            .child(row("primary", |button| button.primary().small()))
            .child(row("default", |button| button.small()))
            .child(row("outline", |button| button.outline().small()))
            .child(row("ghost", |button| button.ghost().small()))
            .child(row("danger", |button| button.danger().small()))
    }

    fn states(&self, cx: &Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_4()
                    .items_center()
                    .child(
                        Checkbox::new("checked")
                            .checked(self.checked)
                            .label("Attach evidence")
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.checked = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("switched")
                            .checked(self.switched)
                            .label("Collapse the rail")
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.switched = *checked;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(Spinner::new().xsmall())
                    .child(ui::caption("Reading the local fixture…", cx))
                    .child(Tag::secondary().small().outline().child("Simulated"))
                    .child(Tag::warning().small().child("Degraded")),
            )
            .child(
                Alert::error("gallery-alert", "The local sample could not be read.")
                    .title("Snapshot unavailable"),
            )
    }

    fn typography(cx: &App) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(
                Label::new("Why is the checkout rollout stalled?")
                    .text_size(px(ui::QUESTION_SIZE))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                Label::new("Readiness probe failed")
                    .text_size(px(ui::RESULT_SIZE))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .max_w(px(ui::READING_WIDTH))
                    .line_height(px(22.))
                    .child(Label::new(
                        "Two of three replicas are ready. The new replica is running, but its readiness probe returns HTTP 503.",
                    )),
            )
            .child(ui::technical("checkout-api-9db2", cx))
            .child(ui::caption("Captions and utility text", cx))
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = v_flex()
            .id("gallery-body")
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .size_full()
            .p_6()
            .child(
                v_flex()
                    .w_full()
                    .max_w(px(760.))
                    .child(
                        v_flex()
                            .pb_6()
                            .gap_1()
                            .child(
                                Label::new("Klyro components")
                                    .text_size(px(ui::QUESTION_SIZE))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(ui::caption(
                                "Development build only. Every control resolves the shared theme.",
                                cx,
                            )),
                    )
                    .child(Self::section("Tokens", Self::tokens(cx), cx))
                    .child(Self::section("Typography", Self::typography(cx), cx))
                    .child(Self::section("Buttons", self.buttons(cx), cx))
                    .child(Self::section("States", self.states(cx), cx))
                    .child(Self::section(
                        "Inputs",
                        v_flex()
                            .gap_3()
                            .max_w(px(420.))
                            .child(Input::new(&self.field).small())
                            .child(Textarea::new(&self.prose)),
                        cx,
                    )),
            );
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .key_context("KlyroGallery")
            .child(
                div()
                    .relative()
                    .size_full()
                    .child(body)
                    .vertical_scrollbar(&self.scroll),
            )
    }
}
