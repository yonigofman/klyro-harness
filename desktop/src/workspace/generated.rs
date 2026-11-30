//! Projects the validated catalog into native Kit controls. Evidence is captured with the turn.
use super::Workspace;
use crate::{
    sessions::{SessionId, Snapshot, State},
    ui::{self, caption, technical},
};
use gpui_kit::{
    component::{
        Selectable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        label::Label,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
        v_flex,
    },
    prelude::*,
    *,
};
use klyro_genui::{Component, MetricSource, Selection, Surface, TableSource};

#[derive(Clone)]
pub(crate) struct ReplicaIntent {
    pub session: SessionId,
    pub turn: usize,
    pub revision: u32,
    pub table: String,
    pub pod: &'static str,
}

impl Workspace {
    pub(super) fn generated_result(
        &self,
        turn: usize,
        surface: &Surface,
        evidence: &'static Snapshot,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let view = ResultView {
            surface,
            evidence,
            turn,
            session: self.active_session().id,
            selected: self.active_session().selected_replica,
        };
        v_flex()
            .id(("result", turn))
            .w_full()
            .max_w(px(ui::READING_WIDTH))
            .child(view.render(surface.root(), cx))
    }

    /// Look up both the control and the row again at dispatch. A delayed click
    /// from another session or an obsolete revision has no authority here.
    pub(crate) fn inspect_replica(&mut self, intent: &ReplicaIntent, cx: &mut Context<Self>) {
        let Some(session) = self.store.active() else {
            return;
        };
        if session.id != intent.session || session.state != State::Ready {
            return;
        }
        let Some(turn) = session.turns.get(intent.turn) else {
            return;
        };
        let (Some(surface), Some(evidence)) = (&turn.surface, turn.evidence) else {
            return;
        };
        if surface.revision() != intent.revision
            || !matches!(
                surface.get(&intent.table),
                Some(Component::Table {
                    source: TableSource::Replicas,
                    select: Selection::InspectReplica
                })
            )
            || !session
                .snapshot
                .is_some_and(|s| s.resource_id == evidence.resource_id)
            || !evidence.pods.iter().any(|p| p.name == intent.pod)
        {
            return;
        }
        self.inspect(false, cx);
        if let Some(session) = self.store.active_mut() {
            session.selected_replica = Some(intent.pod);
        }
    }
}

struct ResultView<'a> {
    surface: &'a Surface,
    evidence: &'static Snapshot,
    session: SessionId,
    turn: usize,
    selected: Option<&'static str>,
}

impl ResultView<'_> {
    fn render(&self, key: &str, cx: &Context<Workspace>) -> AnyElement {
        let component = self.surface.get(key).expect("validated reference");
        let body = match component {
            Component::Text(text) => Label::new(text.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .into_any_element(),
            Component::Metric(MetricSource::ReadyReplicas) => {
                let (ready, total) = self.evidence.readiness();
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        technical(format!("{ready} / {total}"), cx)
                            .text_size(px(ui::RESULT_SIZE))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(caption("ready replicas", cx))
                    .into_any_element()
            }
            Component::Column(children) => v_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .children(children.iter().map(|id| self.render(id, cx)))
                .into_any_element(),
            Component::Infrastructure(_) => {
                caption("This view requires deployment evidence.", cx).into_any_element()
            }
            Component::Table {
                source: TableSource::Replicas,
                select: Selection::InspectReplica,
            } => self.table(key, cx).into_any_element(),
        };
        div()
            .id(SharedString::from(key.to_owned()))
            .min_w_0()
            .child(body)
            .into_any_element()
    }

    fn table(&self, key: &str, cx: &Context<Workspace>) -> Table {
        let header = TableRow::new()
            .child(TableHead::new().col_span(2).child(caption("Replica", cx)))
            .child(
                TableHead::new()
                    .text_right()
                    .child(caption("Readiness", cx)),
            );
        let rows = self.evidence.pods.iter().map(|pod| {
            let intent = ReplicaIntent {
                session: self.session,
                turn: self.turn,
                revision: self.surface.revision(),
                table: key.to_owned(),
                pod: pod.name,
            };
            let button = Button::new("inspect-replica")
                .small()
                .ghost()
                .debug_selector(move || format!("inspect-{}", pod.name))
                .selected(self.selected == Some(pod.name))
                .accessibility_label(format!("Inspect {}", pod.name))
                .tooltip(format!("Inspect {} in the recorded snapshot", pod.name))
                .child(technical(pod.name, cx).truncate())
                .on_click(cx.listener(move |this, _, _, cx| this.inspect_replica(&intent, cx)));
            TableRow::new()
                .id(pod.name)
                .child(TableCell::new().col_span(2).child(button))
                .child(
                    TableCell::new()
                        .text_right()
                        .child(ui::replica_status(pod.ready, cx)),
                )
        });
        Table::new()
            .small()
            .w_full()
            .accessibility_label("Recorded replica readiness")
            .child(TableHeader::new().child(header))
            .child(TableBody::new().children(rows))
    }
}
