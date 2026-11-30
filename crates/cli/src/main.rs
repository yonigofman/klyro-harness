use klyro_agent::{Event, Provider, Step, Tool, run};
use klyro_policy::Risk;

struct DemoProvider;
impl Provider for DemoProvider {
    fn next(&mut self, history: &[Event]) -> Result<Step, String> {
        if history.len() == 1 {
            Ok(Step::Call {
                name: "demo.cluster".into(),
                input: String::new(),
            })
        } else {
            Ok(Step::Finish(
                "Synthetic cluster: one unhealthy workload. No live infrastructure accessed."
                    .into(),
            ))
        }
    }
}

struct DemoTool;
impl Tool for DemoTool {
    fn name(&self) -> &str {
        "demo.cluster"
    }
    fn risk(&self) -> Risk {
        Risk::ReadOnly
    }
    fn execute(&self, _: &str) -> Result<String, String> {
        Ok("SIMULATED: 9/10 workloads healthy".into())
    }
}

fn main() -> Result<(), String> {
    let events = run(&mut DemoProvider, &[&DemoTool], "Inspect demo cluster", 4)?;
    for event in events {
        println!("{event:?}");
    }
    Ok(())
}
