//! Reusable conversation presentation: a submitted prompt, an agent reply,
//! Markdown and code, the recorded tool calls and the state of a turn.
//!
//! These components take data and callbacks, never the workspace, so the
//! transcript, the gallery and any later generated surface draw a turn the
//! same way. Wiring lives in [`crate::workspace`].
mod message;
mod tool_calls;

pub use message::{
    ToolCall, agent_signature, chat_markdown, markdown, message_actions, prompt_bubble, run_state,
};
pub use tool_calls::{run_activity, tool_calls};
