//! Applies runtime events to the originating turn, including when a different session is open.
use super::{RunState, SessionId, Workspace};
use gpui_kit::prelude::*;
use klyro_agent::{
    CancellationToken, EventKind, Failure, FixtureProvider, FixtureTool, Limits, Request, RunId,
    run,
};

impl Workspace {
    pub(super) fn cancel_run(&mut self, session: SessionId) {
        if let Some(cancel) = self.runs.remove(&session) {
            cancel.cancel();
        }
    }

    pub(super) fn start_run(
        &mut self,
        session: SessionId,
        turn: usize,
        id: RunId,
        question: String,
        fixture: &'static str,
        cx: &mut Context<Self>,
    ) {
        let show_replicas = self
            .store
            .by_id(session)
            .and_then(|s| s.turns.get(turn))
            .is_some_and(|t| t.evidence.is_some());
        self.cancel_run(session);
        let cancel = CancellationToken::new();
        self.runs.insert(session, cancel.clone());
        let timer = cx.background_executor().clone();
        cx.spawn(async move |workspace, cx| {
            let mut provider = FixtureProvider::new(move |duration| timer.timer(duration))
                .with_replica_surface(show_replicas);
            let _ = run(
                Request {
                    id,
                    question: &question,
                },
                &mut provider,
                &[&FixtureTool(fixture)],
                Limits::default(),
                &cancel,
                |event| {
                    let _ = workspace.update(cx, |this, cx| {
                        let Some(index) = this.store.index_of(session) else {
                            return;
                        };
                        let Some(entry) = this
                            .store
                            .get_mut(index)
                            .and_then(|s| s.turns.get_mut(turn))
                        else {
                            return;
                        };
                        if !matches!(
                            event.kind,
                            EventKind::AnswerDelta(_) | EventKind::Surface(_)
                        ) {
                            entry.activity.push(event.clone());
                        }
                        if entry.state == RunState::Stopped {
                            cx.notify();
                            return;
                        }
                        match event.kind {
                            EventKind::Surface(surface) => entry.surface = Some(surface),
                            EventKind::AnswerDelta(text) => {
                                entry.answer.get_or_insert_with(String::new).push_str(&text);
                                entry.state = RunState::Streaming;
                            }
                            EventKind::Finished(result) => {
                                entry.state = match result {
                                    Ok(()) => RunState::Complete,
                                    Err(Failure::Cancelled) => RunState::Stopped,
                                    Err(error) => {
                                        entry.answer = Some(error.to_string());
                                        RunState::Failed
                                    }
                                };
                                this.runs.remove(&session);
                                this.composers[index].update(cx, |composer, cx| {
                                    composer.running = false;
                                    cx.notify();
                                });
                            }
                            _ => {}
                        }
                        if index == this.store.active_index() {
                            this.scroll.scroll_to_bottom();
                        }
                        cx.notify();
                    });
                },
            )
            .await;
        })
        .detach();
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        for token in self.runs.values() {
            token.cancel();
        }
    }
}
