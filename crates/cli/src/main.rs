mod ollama;

use klyro_agent::{
    CancellationToken, EventKind, FixtureProvider, FixtureTool, Limits, Provider, Request, RunId,
    run,
};
use std::future::ready;

const QUESTION: &str = "Explain the readiness of the synthetic demo workload.";
const FIXTURE: &str = "Synthetic cluster: nine of ten workloads are ready. One workload is waiting for a readiness probe.";

async fn demo(provider: &mut dyn Provider) -> Result<(), klyro_agent::Failure> {
    run(
        Request {
            id: RunId {
                session: 1,
                turn: 1,
            },
            question: QUESTION,
        },
        provider,
        &[&FixtureTool(FIXTURE)],
        Limits::default(),
        &CancellationToken::new(),
        |event| match event.kind {
            EventKind::AnswerDelta(text) => println!("{text}"),
            kind => println!(
                "[{}.{} #{}] {kind:?}",
                event.run.session, event.run.turn, event.sequence
            ),
        },
    )
    .await
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    match args.as_slice() {
        [] => runtime.block_on(demo(&mut FixtureProvider::new(|_| ready(()))))?,
        [flag] if flag == "--ollama-local" => {
            runtime.block_on(demo(&mut ollama::LocalProvider::default()))?
        }
        _ => return Err("Usage: klyro-cli [--ollama-local]".into()),
    }
    Ok(())
}
