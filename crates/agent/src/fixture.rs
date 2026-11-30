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
    replica_surface: bool,
}

impl<F> FixtureProvider<F> {
    pub fn with_replica_surface(mut self, enabled: bool) -> Self {
        self.replica_surface = enabled;
        self
    }

    pub fn new(pause: F) -> Self {
        Self {
            stage: 0,
            pause,
            replica_surface: false,
        }
    }
}

#[async_trait]
impl<F, T> Provider for FixtureProvider<F>
where
    F: Fn(Duration) -> T + Send,
    T: Future<Output = ()> + Send,
{
    async fn next(&mut self, _: &str, observation: Option<&Observation>) -> Result<Step, Failure> {
        loop {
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
                    return Ok(Step::Paragraph(first.to_owned()));
                }
                3 if self.replica_surface => {
                    return Ok(Step::Surface {
                        revision: 1,
                        patches: klyro_genui::fixtures::SUMMARY.into(),
                    });
                }
                3 => continue,
                4 => {
                    (self.pause)(Duration::from_millis(1650)).await;
                    if !rest.is_empty() {
                        return Ok(Step::Paragraph(rest.to_owned()));
                    }
                }
                5 if self.replica_surface => {
                    return Ok(Step::Surface {
                        revision: 2,
                        patches: klyro_genui::fixtures::TABLE.into(),
                    });
                }
                _ => return Ok(Step::Finish),
            }
        }
    }
}
