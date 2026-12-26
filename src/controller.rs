//! Plain-Rust story instance controller with zero embedded Dioxus `Signal`s.

use std::any::Any;
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::Element;
use storycore::{
    CodegenTemplate, ControlError, ControlSpec, ControlValue, EventKind, PresentationSpec,
    StoryControls, StoryEventLog, StoryFixture, StoryPreset, SubstoryMeta, ThemeMode,
    generate_rsx,
};

use crate::context::{StoryContext, StoryRenderCtx};

/// Action callback registered on a [`StoryInstance`].
pub type StoryActionHandler<S> = Rc<dyn Fn(&mut S, &mut StoryEventLog) -> Result<(), String>>;

/// Render callback invoked by [`StoryInstance::render_with`].
pub type StoryRenderFn<S> = Rc<dyn Fn(&S, &StoryRenderCtx<S>) -> Element>;

/// Typed fixture initializer registered via `TypedStory::with_fixture`.
pub type StoryFixtureInit<S> = Rc<dyn Fn(&mut S)>;

/// Typed RSX codegen callback (`&S`, `include_defaults`).
pub type StoryCodegenFn<S> = Rc<dyn Fn(&S, bool) -> String>;

/// Read-only state inspector callback.
pub type StoryInspectFn<S> = Rc<dyn Fn(&S) -> Vec<(String, String)>>;

/// Runtime reset callback executed on every remount epoch bump.
pub type StoryRuntimeResetFn<S> = Rc<dyn Fn(&mut S)>;

pub(crate) fn now_timestamp_ms() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
}

/// Object-safe, plain-Rust controller interface for a live story instance.
///
/// Implementations hold zero embedded Dioxus `Signal`s so instances can be
/// constructed, mutated, preset-applied, and verified both inside and outside
/// a Dioxus `VirtualDom` without Signal runtime panics.
pub trait DynStoryInstance: Any {
    /// Returns the static control specifications for this story.
    fn control_specs(&self) -> &[ControlSpec];

    /// Snapshots all current control values keyed by `ControlSpec::key`.
    fn control_values(&self) -> BTreeMap<String, ControlValue>;

    /// Validates and sets a single control value by key.
    fn set_control_value(&mut self, key: &str, value: ControlValue) -> Result<(), ControlError>;

    /// Resets all opted-in controls back to their default values without mutating unmarked fields.
    fn reset_controls(&mut self);

    /// Returns the currently active preset ID, if any.
    fn active_preset(&self) -> Option<&str>;

    /// Applies a named [`StoryPreset`] atomically (controls, substory, and presentation).
    fn apply_preset(&mut self, preset: &StoryPreset) -> Result<(), ControlError>;

    /// Returns the currently active fixture ID, if any.
    fn active_fixture(&self) -> Option<&str>;

    /// Returns the preset ID most recently applied (retained across control edits until reset).
    fn origin_preset(&self) -> Option<&str>;

    /// Returns the fixture ID most recently applied (retained across control edits until reset).
    fn origin_fixture(&self) -> Option<&str>;

    /// Applies a [`StoryFixture`]: controls, presentation, typed runtime init, then
    /// [`DynStoryInstance::sync_runtime_after_remount`]. Clears `active_preset`.
    fn apply_fixture(&mut self, fixture: &StoryFixture) -> Result<(), ControlError>;

    /// Invokes the registered runtime-reset callback so live mirrored fields resync with
    /// their `default_*` / `init_*` counterparts after a remount.
    fn sync_runtime_after_remount(&mut self);

    /// Returns read-only state-inspector key/value pairs (empty when none registered).
    fn inspect_state(&self) -> Vec<(String, String)>;

    /// Renders RSX codegen with the typed callback when registered, else `fallback` via
    /// [`storycore::generate_rsx`] (empty string when neither is available).
    fn render_codegen(&self, fallback: Option<&CodegenTemplate>, include_defaults: bool) -> String;

    /// Renders styled RSX codegen (retaining `class` and `style`) when registered, falling
    /// back to [`DynStoryInstance::render_codegen`] when unavailable.
    fn render_styled_codegen(
        &self,
        fallback: Option<&CodegenTemplate>,
        include_defaults: bool,
    ) -> String {
        self.render_codegen(fallback, include_defaults)
    }

    /// Returns the currently selected substory capture key, if any.
    fn active_substory(&self) -> Option<&'static str>;

    /// Selects or clears the active substory capture key.
    fn select_substory(&mut self, key: Option<&'static str>);

    /// Returns the active stage presentation framing.
    fn presentation(&self) -> PresentationSpec;

    /// Updates the active stage presentation framing.
    fn set_presentation(&mut self, pres: PresentationSpec);

    /// Returns the bounded event and state-transition log.
    fn event_log(&self) -> &StoryEventLog;

    /// Returns a mutable reference to the bounded event and state-transition log.
    fn event_log_mut(&mut self) -> &mut StoryEventLog;

    /// Invokes a named action hook registered on this story.
    fn invoke_action(&mut self, action_id: &str) -> Result<(), String>;

    /// Renders this story's Dioxus `Element` using the instance's presentation theme.
    fn render_with(&self, story_ctx: &StoryContext) -> Element {
        self.render_with_theme(story_ctx, self.presentation().theme)
    }

    /// Renders this story's Dioxus `Element` with an explicit render-time `theme`.
    fn render_with_theme(&self, story_ctx: &StoryContext, theme: ThemeMode) -> Element;

    /// Returns `&dyn Any` for concrete downcasting.
    fn as_any(&self) -> &dyn Any;

    /// Returns `&mut dyn Any` for safe typed state mutation via [`StoryRenderCtx::update_state`].
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Generic plain-Rust story instance wrapping typed state `S`.
pub struct StoryInstance<S: StoryControls + Clone + 'static> {
    state: S,
    specs: Vec<ControlSpec>,
    substories: &'static [SubstoryMeta],
    active_preset: Option<String>,
    active_fixture: Option<String>,
    origin_preset: Option<String>,
    origin_fixture: Option<String>,
    active_substory: Option<&'static str>,
    presentation: PresentationSpec,
    event_log: StoryEventLog,
    actions: BTreeMap<String, StoryActionHandler<S>>,
    fixture_inits: BTreeMap<String, StoryFixtureInit<S>>,
    typed_codegen: Option<StoryCodegenFn<S>>,
    styled_codegen: Option<StoryCodegenFn<S>>,
    state_inspector: Option<StoryInspectFn<S>>,
    runtime_reset: Option<StoryRuntimeResetFn<S>>,
    render_fn: StoryRenderFn<S>,
}

impl<S: StoryControls + Clone + 'static> StoryInstance<S> {
    /// Creates a new `StoryInstance` from initial state and a render callback.
    pub fn new(state: S, render_fn: StoryRenderFn<S>) -> Self {
        let specs = state.control_specs();
        Self {
            state,
            specs,
            substories: &[],
            active_preset: None,
            active_fixture: None,
            origin_preset: None,
            origin_fixture: None,
            active_substory: None,
            presentation: PresentationSpec::default(),
            event_log: StoryEventLog::default(),
            actions: BTreeMap::new(),
            fixture_inits: BTreeMap::new(),
            typed_codegen: None,
            styled_codegen: None,
            state_inspector: None,
            runtime_reset: None,
            render_fn,
        }
    }

    /// Registers typed fixture initializers keyed by fixture id.
    pub fn with_fixture_inits(mut self, inits: BTreeMap<String, StoryFixtureInit<S>>) -> Self {
        self.fixture_inits = inits;
        self
    }

    /// Registers the typed RSX codegen callback.
    pub fn with_typed_codegen(mut self, f: Option<StoryCodegenFn<S>>) -> Self {
        self.typed_codegen = f;
        self
    }

    /// Registers the typed styled RSX codegen callback.
    pub fn with_styled_codegen(mut self, f: Option<StoryCodegenFn<S>>) -> Self {
        self.styled_codegen = f;
        self
    }

    /// Registers the read-only state inspector callback.
    pub fn with_state_inspector(mut self, f: Option<StoryInspectFn<S>>) -> Self {
        self.state_inspector = f;
        self
    }

    /// Registers the runtime-reset callback.
    pub fn with_runtime_reset(mut self, f: Option<StoryRuntimeResetFn<S>>) -> Self {
        self.runtime_reset = f;
        self
    }

    fn run_runtime_reset(&mut self) {
        if let Some(f) = self.runtime_reset.clone() {
            f(&mut self.state);
        }
    }

    /// Attaches static substory metadata used to resolve preset substory keys.
    pub fn with_substories(mut self, substories: &'static [SubstoryMeta]) -> Self {
        self.substories = substories;
        self
    }

    /// Sets the initial presentation framing.
    pub fn with_presentation(mut self, presentation: PresentationSpec) -> Self {
        self.presentation = presentation;
        self
    }

    /// Replaces the registered action map.
    pub fn with_actions(mut self, actions: BTreeMap<String, StoryActionHandler<S>>) -> Self {
        self.actions = actions;
        self
    }

    /// Registers a single named action hook.
    pub fn with_action(
        mut self,
        id: impl Into<String>,
        handler: StoryActionHandler<S>,
    ) -> Self {
        self.actions.insert(id.into(), handler);
        self
    }

    /// Returns a shared reference to the underlying typed state `S`.
    pub fn state(&self) -> &S {
        &self.state
    }

    /// Returns a mutable reference to the underlying typed state `S`.
    pub fn state_mut(&mut self) -> &mut S {
        &mut self.state
    }

    /// Returns simultaneous mutable references to the typed state `S` and event log.
    pub fn state_and_log_mut(&mut self) -> (&mut S, &mut StoryEventLog) {
        (&mut self.state, &mut self.event_log)
    }
}

impl<S: StoryControls + Clone + 'static> DynStoryInstance for StoryInstance<S> {
    fn control_specs(&self) -> &[ControlSpec] {
        &self.specs
    }

    fn control_values(&self) -> BTreeMap<String, ControlValue> {
        self.state.control_values()
    }

    fn set_control_value(&mut self, key: &str, value: ControlValue) -> Result<(), ControlError> {
        let detail = value.to_query_string();
        self.state.set_control_value(key, value)?;
        self.active_preset = None;
        self.active_fixture = None;
        self.event_log.record(
            now_timestamp_ms(),
            EventKind::ControlChange,
            key,
            Some(detail),
        );
        Ok(())
    }

    fn reset_controls(&mut self) {
        self.state.reset_controls();
        self.active_preset = None;
        self.active_fixture = None;
        self.origin_preset = None;
        self.origin_fixture = None;
        self.event_log
            .record(now_timestamp_ms(), EventKind::Reset, "reset", None);
    }

    fn active_preset(&self) -> Option<&str> {
        self.active_preset.as_deref()
    }

    fn apply_preset(&mut self, preset: &StoryPreset) -> Result<(), ControlError> {
        let mut next_state = self.state.clone();
        next_state.reset_controls();
        for (key, value) in &preset.controls {
            next_state.set_control_value(key, value.clone())?;
        }
        self.state = next_state;
        self.active_preset = Some(preset.id.clone());
        self.active_fixture = None;
        self.origin_preset = Some(preset.id.clone());
        self.origin_fixture = None;
        self.run_runtime_reset();

        if let Some(sub_key) = &preset.substory
            && let Some(meta) = self.substories.iter().find(|m| m.key == sub_key.as_str())
        {
            self.active_substory = Some(meta.key);
        }

        if let Some(pres) = preset.presentation {
            self.presentation = pres;
        }

        self.event_log.record(
            now_timestamp_ms(),
            EventKind::PresetApplied,
            &preset.id,
            Some(preset.label.clone()),
        );
        Ok(())
    }

    fn active_fixture(&self) -> Option<&str> {
        self.active_fixture.as_deref()
    }

    fn origin_preset(&self) -> Option<&str> {
        self.origin_preset.as_deref()
    }

    fn origin_fixture(&self) -> Option<&str> {
        self.origin_fixture.as_deref()
    }

    fn apply_fixture(&mut self, fixture: &StoryFixture) -> Result<(), ControlError> {
        let mut next_state = self.state.clone();
        next_state.reset_controls();
        for (key, value) in &fixture.controls {
            next_state.set_control_value(key, value.clone())?;
        }
        if let Some(init) = self.fixture_inits.get(&fixture.id) {
            init(&mut next_state);
        }
        self.state = next_state;
        self.active_fixture = Some(fixture.id.clone());
        self.active_preset = None;
        self.origin_fixture = Some(fixture.id.clone());
        self.origin_preset = None;
        if let Some(pres) = fixture.presentation {
            self.presentation = pres;
        }
        self.sync_runtime_after_remount();
        self.event_log.record(
            now_timestamp_ms(),
            EventKind::PresetApplied,
            &fixture.id,
            Some(fixture.label.clone()),
        );
        Ok(())
    }

    fn sync_runtime_after_remount(&mut self) {
        self.run_runtime_reset();
    }

    fn inspect_state(&self) -> Vec<(String, String)> {
        match &self.state_inspector {
            Some(f) => f(&self.state),
            None => Vec::new(),
        }
    }

    fn render_codegen(&self, fallback: Option<&CodegenTemplate>, include_defaults: bool) -> String {
        if let Some(f) = &self.typed_codegen {
            return f(&self.state, include_defaults);
        }
        match fallback {
            Some(template) => generate_rsx(
                template,
                &self.specs,
                &self.state.control_values(),
                include_defaults,
            ),
            None => String::new(),
        }
    }

    fn render_styled_codegen(
        &self,
        fallback: Option<&CodegenTemplate>,
        include_defaults: bool,
    ) -> String {
        if let Some(f) = &self.styled_codegen {
            return f(&self.state, include_defaults);
        }
        self.render_codegen(fallback, include_defaults)
    }

    fn active_substory(&self) -> Option<&'static str> {
        self.active_substory
    }

    fn select_substory(&mut self, key: Option<&'static str>) {
        self.active_substory = key;
        self.event_log.record(
            now_timestamp_ms(),
            EventKind::SubstorySelected,
            key.unwrap_or("all"),
            None,
        );
    }

    fn presentation(&self) -> PresentationSpec {
        self.presentation
    }

    fn set_presentation(&mut self, pres: PresentationSpec) {
        self.presentation = pres;
    }

    fn event_log(&self) -> &StoryEventLog {
        &self.event_log
    }

    fn event_log_mut(&mut self) -> &mut StoryEventLog {
        &mut self.event_log
    }

    fn invoke_action(&mut self, action_id: &str) -> Result<(), String> {
        let handler = self
            .actions
            .get(action_id)
            .cloned()
            .ok_or_else(|| format!("unknown story action '{action_id}'"))?;
        self.event_log.record(
            now_timestamp_ms(),
            EventKind::ActionInvoked,
            action_id,
            None,
        );
        handler(&mut self.state, &mut self.event_log)
    }

    fn render_with_theme(&self, story_ctx: &StoryContext, theme: ThemeMode) -> Element {
        let render_ctx = StoryRenderCtx::<S>::new(story_ctx.clone(), theme);
        (self.render_fn)(&self.state, &render_ctx)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;
    use storycore::{StoryChoice, StoryControls, ThemeMode, ViewportPreset};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
    #[story(crate = "::storycore")]
    enum Variant {
        #[default]
        Primary,
        Danger,
    }

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storycore")]
    struct TestControls {
        #[story(control(label = "Variant"))]
        variant: Variant,
        #[story(control(label = "Disabled"))]
        disabled: bool,
        #[story(control(label = "Count", min = 0, max = 10))]
        count: i32,
        /// Unmarked story-owned runtime state.
        clicks: u32,
    }

    impl Default for TestControls {
        fn default() -> Self {
            Self {
                variant: Variant::Primary,
                disabled: false,
                count: 1,
                clicks: 0,
            }
        }
    }

    const TEST_SUBSTORIES: &[SubstoryMeta] = &[
        SubstoryMeta::new("default", "Default", ""),
        SubstoryMeta::new("sizes", "Sizes", ""),
    ];

    fn make_instance() -> StoryInstance<TestControls> {
        StoryInstance::new(
            TestControls::default(),
            Rc::new(|state, _ctx| {
                rsx! {
                    div { "{state.clicks}" }
                }
            }),
        )
        .with_substories(TEST_SUBSTORIES)
        .with_action(
            "click",
            Rc::new(|state, log| {
                let before = state.clicks.to_string();
                state.clicks += 1;
                let after = state.clicks.to_string();
                log.record_transition(now_timestamp_ms(), "click", before, after, None);
                Ok(())
            }),
        )
    }

    #[test]
    fn headless_controller_lifecycle_without_dioxus_runtime() {
        let mut inst = make_instance();

        // Controls mutation & validation
        inst.set_control_value("disabled", ControlValue::Boolean(true))
            .expect("set disabled");
        inst.set_control_value("count", ControlValue::Integer(5))
            .expect("set count");
        assert!(inst.set_control_value("count", ControlValue::Integer(99)).is_err());

        // Action mutates unmarked field & logs transition
        inst.invoke_action("click").expect("invoke click");
        assert_eq!(inst.state().clicks, 1);
        assert_eq!(
            inst.event_log().last().and_then(|e| e.state_after.as_deref()),
            Some("1")
        );

        // Reset restores marked controls without touching unmarked clicks
        inst.reset_controls();
        assert_eq!(inst.state().clicks, 1);
        assert!(!inst.state().disabled);
        assert_eq!(inst.state().count, 1);

        // Preset application sets controls, substory, and presentation atomically
        let preset = StoryPreset::new("danger-mobile", "Danger Mobile")
            .with_substory("sizes")
            .with_control("variant", ControlValue::Choice(String::from("danger")))
            .with_control("count", ControlValue::Integer(7))
            .with_presentation(
                PresentationSpec::new()
                    .with_theme(ThemeMode::Dark)
                    .with_viewport(ViewportPreset::Mobile),
            );
        inst.apply_preset(&preset).expect("apply preset");
        assert_eq!(inst.active_preset(), Some("danger-mobile"));
        assert_eq!(inst.active_substory(), Some("sizes"));
        assert_eq!(inst.presentation().theme, ThemeMode::Dark);
        assert_eq!(inst.presentation().viewport, ViewportPreset::Mobile);
        assert_eq!(inst.state().variant, Variant::Danger);
        assert_eq!(inst.state().count, 7);

        // Failed preset leaves state untouched
        let bad_preset = StoryPreset::new("bad", "Bad")
            .with_control("disabled", ControlValue::Boolean(true))
            .with_control("count", ControlValue::Integer(500));
        assert!(inst.apply_preset(&bad_preset).is_err());
        assert_eq!(inst.active_preset(), Some("danger-mobile"));
        assert!(!inst.state().disabled);
        assert_eq!(inst.state().count, 7);
    }
}
