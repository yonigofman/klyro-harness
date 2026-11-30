#![forbid(unsafe_code)]

use klyro_policy::{Risk, allowed};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    User(String),
    ToolRequested(String),
    ToolResult(String),
    ToolDenied(String),
    Answer(String),
}

pub enum Step {
    Call { name: String, input: String },
    Finish(String),
}

pub trait Provider {
    fn next(&mut self, history: &[Event]) -> Result<Step, String>;
}

pub trait Tool {
    fn name(&self) -> &str;
    fn risk(&self) -> Risk;
    fn execute(&self, input: &str) -> Result<String, String>;
}

pub fn run(
    provider: &mut dyn Provider,
    tools: &[&dyn Tool],
    prompt: &str,
    max_steps: usize,
) -> Result<Vec<Event>, String> {
    let mut history = vec![Event::User(prompt.into())];
    for _ in 0..max_steps {
        match provider.next(&history)? {
            Step::Finish(answer) => {
                history.push(Event::Answer(answer));
                return Ok(history);
            }
            Step::Call { name, input } => {
                history.push(Event::ToolRequested(name.clone()));
                match tools.iter().find(|tool| tool.name() == name) {
                    Some(tool) if allowed(tool.risk()) => {
                        history.push(Event::ToolResult(tool.execute(&input)?));
                    }
                    _ => history.push(Event::ToolDenied(name)),
                }
            }
        }
    }
    Err("agent step budget exhausted".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct AlwaysCall;
    impl Provider for AlwaysCall {
        fn next(&mut self, _: &[Event]) -> Result<Step, String> {
            Ok(Step::Call {
                name: "unknown".into(),
                input: String::new(),
            })
        }
    }

    #[test]
    fn bounded_loop() {
        assert!(run(&mut AlwaysCall, &[], "test", 2).is_err());
    }

    struct FinishAfterDenial;
    impl Provider for FinishAfterDenial {
        fn next(&mut self, history: &[Event]) -> Result<Step, String> {
            if history.len() == 1 {
                Ok(Step::Call {
                    name: "delete".into(),
                    input: String::new(),
                })
            } else {
                assert!(matches!(history.last(), Some(Event::ToolDenied(_))));
                Ok(Step::Finish("blocked".into()))
            }
        }
    }

    struct Delete;
    impl Tool for Delete {
        fn name(&self) -> &str {
            "delete"
        }
        fn risk(&self) -> Risk {
            Risk::Destructive
        }
        fn execute(&self, _: &str) -> Result<String, String> {
            panic!("must not execute")
        }
    }

    #[test]
    fn blocks_destructive_tools() {
        assert!(run(&mut FinishAfterDenial, &[&Delete], "test", 2).is_ok());
    }
}
