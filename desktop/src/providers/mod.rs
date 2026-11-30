//! Provider identity, catalog entries and connection state shared by desktop surfaces.
mod account;
pub(crate) use account::{Account, State as ConnectionState};
use gpui_kit::{SharedString, component::select::SelectItem};
use klyro_agent::ModelInfo;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    ChatGpt,
    Demo,
}

pub const PROVIDERS: [Provider; 2] = [Provider::ChatGpt, Provider::Demo];

impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Self::ChatGpt => "ChatGPT",
            Self::Demo => "Offline demo",
        }
    }
    pub fn is_demo(self) -> bool {
        self == Self::Demo
    }
    pub fn placeholder(self) -> &'static str {
        match self {
            Self::ChatGpt => "Message ChatGPT or @ a sample resource…",
            Self::Demo => "Ask about this workspace, @ a resource, or / a skill…",
        }
    }
}
impl SelectItem for Provider {
    type Value = Self;
    fn title(&self) -> SharedString {
        self.name().into()
    }
    fn value(&self) -> &Self {
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub provider: Provider,
    pub info: Arc<ModelInfo>,
}

impl Model {
    pub fn source_label(&self) -> String {
        format!("{} · {}", self.provider.name(), self.info.display_name)
    }
}
impl SelectItem for Model {
    type Value = Self;
    fn title(&self) -> SharedString {
        self.info.display_name.clone().into()
    }
    fn value(&self) -> &Self {
        self
    }
}

/// Chosen at application startup. Tests and the capture window explicitly open the demo.
pub struct LaunchProvider(pub Provider);
impl gpui_kit::Global for LaunchProvider {}
