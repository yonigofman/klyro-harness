use super::*;
use futures::{
    executor::block_on,
    future::{pending, ready},
};
use std::sync::atomic::{AtomicBool, Ordering};

const ID: RunId = RunId {
    session: 4,
    turn: 7,
};

fn record(provider: &mut dyn Provider, tools: &[&dyn Tool], limits: Limits) -> Vec<Event> {
    let mut events = vec![];
    let result = block_on(run(
        Request {
            id: ID,
            question: "demo",
        },
        provider,
        tools,
        limits,
        &CancellationToken::new(),
        |event| events.push(event),
    ));
    assert_eq!(events.last().unwrap().kind, EventKind::Finished(result));
    events
}

#[test]
fn ordered_events_correlate_reads_and_stream_the_answer() {
    let events = record(
        &mut FixtureProvider::new(|_| ready(())),
        &[&FixtureTool("first\n\nsecond")],
        Limits::default(),
    );
    assert!(
        events
            .iter()
            .enumerate()
            .all(|(index, e)| e.run == ID && e.sequence == index)
    );
    assert_eq!(events[1].step, events[2].step);
    assert_eq!(
        events.into_iter().map(|e| e.kind).collect::<Vec<_>>(),
        [
            EventKind::Started,
            EventKind::Requested(Some("fixture.read")),
            EventKind::Read("fixture.read"),
            EventKind::AnswerDelta("first".into()),
            EventKind::AnswerDelta("\n\nsecond".into()),
            EventKind::Finished(Ok(()))
        ]
    );
}

struct Probe {
    name: &'static str,
    risk: Risk,
    entered: AtomicBool,
    fail: bool,
}
#[async_trait]
impl Tool for Probe {
    fn name(&self) -> &'static str {
        self.name
    }
    fn risk(&self) -> Risk {
        self.risk
    }
    async fn read(&self, _: ReadInput) -> Result<Reading, Failure> {
        self.entered.store(true, Ordering::Relaxed);
        if self.fail {
            Err(Failure::Tool)
        } else {
            pending().await
        }
    }
}

#[test]
fn unknown_and_write_tools_are_denied_without_execution() {
    for (name, risk) in [
        ("unregistered", Risk::ReadOnly),
        ("fixture.read", Risk::Mutating),
        ("fixture.read", Risk::Destructive),
    ] {
        let probe = Probe {
            name,
            risk,
            entered: AtomicBool::new(false),
            fail: true,
        };
        let events = record(
            &mut FixtureProvider::new(|_| ready(())),
            &[&probe],
            Limits::default(),
        );
        assert!(events.iter().any(|e| e.kind == EventKind::Denied));
        assert!(!probe.entered.load(Ordering::Relaxed));
    }
}

#[test]
fn time_budget_interrupts_pending_tool_and_provider() {
    let probe = Probe {
        name: "fixture.read",
        risk: Risk::ReadOnly,
        entered: AtomicBool::new(false),
        fail: false,
    };
    for tool in [&probe as &dyn Tool, &FixtureTool("demo")] {
        let events = record(
            &mut FixtureProvider::new(|_| pending()),
            &[tool],
            Limits {
                duration: Duration::from_millis(15),
                ..Limits::default()
            },
        );
        assert_eq!(
            events.last().unwrap().kind,
            EventKind::Finished(Err(Failure::Timeout))
        );
    }
    assert!(probe.entered.load(Ordering::Relaxed));
}

#[test]
fn cancellation_interrupts_an_inflight_read() {
    let cancel = CancellationToken::new();
    let probe = Probe {
        name: "fixture.read",
        risk: Risk::ReadOnly,
        entered: AtomicBool::new(false),
        fail: false,
    };
    let mut provider = FixtureProvider::new(|_| ready(()));
    let tools: &[&dyn Tool] = &[&probe];
    let mut events = vec![];
    let task = run(
        Request {
            id: ID,
            question: "test",
        },
        &mut provider,
        tools,
        Limits::default(),
        &cancel,
        |e| events.push(e),
    );
    let (result, ()) = block_on(futures::future::join(task, async {
        assert!(probe.entered.load(Ordering::Relaxed));
        cancel.cancel();
    }));
    assert_eq!(result, Err(Failure::Cancelled));
    assert_eq!(events.last().unwrap().kind, EventKind::Finished(result));
}

#[test]
fn step_and_byte_limits_end_the_stream() {
    for (limits, failure) in [
        (
            Limits {
                steps: 1,
                ..Limits::default()
            },
            Failure::Steps,
        ),
        (
            Limits {
                bytes: 20,
                ..Limits::default()
            },
            Failure::Size,
        ),
    ] {
        let events = record(
            &mut FixtureProvider::new(|_| ready(())),
            &[&FixtureTool("oversized fixture")],
            limits,
        );
        assert_eq!(
            events.last().unwrap().kind,
            EventKind::Finished(Err(failure))
        );
    }
}

#[test]
fn credential_shaped_fixture_data_and_tool_errors_do_not_leak() {
    let events = record(
        &mut FixtureProvider::new(|_| ready(())),
        &[&FixtureTool("Authorization: Bearer hidden-test-value")],
        Limits::default(),
    );
    assert!(
        events
            .iter()
            .any(|e| e.kind == EventKind::AnswerDelta("[redacted]".into()))
    );
    assert!(!format!("{events:?}").contains("hidden-test-value"));
    let probe = Probe {
        name: "fixture.read",
        risk: Risk::ReadOnly,
        entered: AtomicBool::new(false),
        fail: true,
    };
    assert_eq!(
        record(
            &mut FixtureProvider::new(|_| ready(())),
            &[&probe],
            Limits::default()
        )
        .last()
        .unwrap()
        .kind,
        EventKind::Finished(Err(Failure::Tool))
    );
}

#[test]
fn provider_sees_redacted_input_and_only_safe_failures_reach_the_observer() {
    struct Unavailable;
    #[async_trait]
    impl Provider for Unavailable {
        async fn next(&mut self, question: &str, _: Option<&Observation>) -> Result<Step, Failure> {
            assert_eq!(question, "[redacted]");
            Err(Failure::Provider)
        }
    }

    let mut events = Vec::new();
    let result = block_on(run(
        Request {
            id: ID,
            question: "Authorization: Bearer hidden-test-value",
        },
        &mut Unavailable,
        &[],
        Limits::default(),
        &CancellationToken::new(),
        |e| events.push(e),
    ));
    assert_eq!(result, Err(Failure::Provider));
    assert_eq!(events.last().unwrap().kind, EventKind::Finished(result));
    assert!(!format!("{events:?}").contains("hidden-test-value"));
}

#[test]
fn invalid_surface_preserves_last_revision_and_cannot_publish_before_a_read() {
    struct Script(std::vec::IntoIter<Step>);
    #[async_trait]
    impl Provider for Script {
        async fn next(&mut self, _: &str, _: Option<&Observation>) -> Result<Step, Failure> {
            Ok(self.0.next().unwrap_or(Step::Finish))
        }
    }
    let first = klyro_genui::fixtures::SUMMARY;
    let second = klyro_genui::fixtures::TABLE;
    let frame = |revision, patches: &str| Step::Surface {
        revision,
        patches: patches.to_owned(),
    };
    let mut provider = Script(
        vec![
            frame(1, first),
            Step::Read {
                name: "fixture.read".into(),
                input: ReadInput::SelectedFixture,
            },
            frame(1, first),
            frame(2, "invalid frame"),
            frame(2, r#"{"op":"replace","path":"/elements/heading","value":{"type":"Text","props":{"text":"s\u0065cret"}}}"#),
            frame(3, second),
            frame(2, second),
            Step::Finish,
        ]
        .into_iter(),
    );
    let events = record(&mut provider, &[&FixtureTool("fixture")], Limits::default());
    let valid: Vec<_> = events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Surface(s) => Some(s),
            _ => None,
        })
        .collect();
    assert_eq!(valid.len(), 2);
    assert!(valid[0].get("pods").is_none());
    assert_eq!(valid[1].revision(), 2);
    let rejections = events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::SurfaceRejected(r) => Some(r),
            _ => None,
        })
        .collect::<Vec<_>>();
    use klyro_genui::Rejection::*;
    assert_eq!(rejections, [MissingSource, Schema, Schema, Order]);
    assert_eq!(events.last().unwrap().kind, EventKind::Finished(Ok(())));
}
