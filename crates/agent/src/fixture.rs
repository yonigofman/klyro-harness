use super::{Failure, Observation, Provider, ReadInput, Reading, Step, Tool, async_trait};
use klyro_policy::Risk;
use std::{future::Future, time::Duration};

pub struct FixtureTool<'a>(pub &'a str);

#[async_trait]
impl Tool for FixtureTool<'_> {
    fn name(&self) -> &'static str {
        "fixture.read"
    }
    fn risk(&self) -> Risk {
        Risk::ReadOnly
    }
    async fn read(&self, _: ReadInput) -> Result<Reading, Failure> {
        Ok(Reading(self.0.to_owned()))
    }
}

/// The host supplies its timer so the same stream runs with desktop virtual time in tests.
pub struct FixtureProvider<F> {
    stage: usize,
    pause: F,
}

impl<F> FixtureProvider<F> {
    pub fn new(pause: F) -> Self {
        Self { stage: 0, pause }
    }
}

#[async_trait]
impl<F, T> Provider for FixtureProvider<F>
where
    F: Fn(Duration) -> T + Send,
    T: Future<Output = ()> + Send,
{
    async fn next(&mut self, _: &str, observation: Option<&Observation>) -> Result<Step, Failure> {
        self.stage += 1;
        if self.stage == 1 {
            return Ok(Step::Read {
                name: "fixture.read".into(),
                input: ReadInput::SelectedFixture,
            });
        }
        let Some(Observation::Read(reading)) = observation else {
            return Err(Failure::Tool);
        };
        let (first, rest) = reading.0.split_once("\n\n").unwrap_or((&reading.0, ""));
        match self.stage {
            2 => {
                (self.pause)(Duration::from_millis(850)).await;
                Ok(Step::Paragraph(first.to_owned()))
            }
            3 => {
                (self.pause)(Duration::from_millis(1650)).await;
                if rest.is_empty() {
                    Ok(Step::Finish)
                } else {
                    Ok(Step::Paragraph(rest.to_owned()))
                }
            }
            _ => Ok(Step::Finish),
        }
    }
}
