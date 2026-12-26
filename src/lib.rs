#![forbid(unsafe_code)]

//! Dual-host embedded story runtime, plain-Rust controller, context, catalog,
//! GPU-safe workbench/stage components, verification runner, and web query bridge for Dioxus.

#[doc(hidden)]
extern crate self as storybooxus;

pub use storybooxus_macros::story_rsx;
pub use storycore;

#[cfg(feature = "lenscore")]
pub use lenscore;

pub mod components;
pub mod context;
pub mod controller;
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub mod query_web;
pub mod story;
#[cfg(feature = "verify")]
pub mod verify;

pub use crate::components::{
    CodePanel, ControlsPanel, EmbeddedStoryWorkbench, EventLogPanel, InspectorTab, StoryStage,
    StorySubstory, StoryWorkbench, WorkbenchPalette, WorkbenchTheme,
};
pub use crate::context::{
    StoryContext, StoryRenderCtx, StoryTokens, apply_query_to_story_instance, try_use_story_context,
};
pub use crate::controller::{
    DynStoryInstance, StoryActionHandler, StoryCodegenFn, StoryFixtureInit, StoryInspectFn,
    StoryInstance, StoryRenderFn, StoryRuntimeResetFn,
};
#[cfg(all(feature = "web", target_arch = "wasm32"))]
pub use crate::query_web::{read_window_query, sync_window_query};
pub use crate::story::{ErasedStory, StoryCatalog, StoryView, TypedStory, parity_manifest_json};
#[cfg(feature = "verify")]
pub use crate::verify::{VerifyConfig, run_story_suite};
