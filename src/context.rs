//! Runtime story context and typed render context for Dioxus components and event callbacks.

use std::cell::{BorrowMutError, Cell, RefCell, RefMut};
use std::marker::PhantomData;
use std::rc::Rc;

use dioxus::prelude::{Element, ReadableExt, Signal, WritableExt, try_consume_context};
use storycore::{
    CodegenTemplate, ControlError, ControlValue, EmbedMode, EventKind, PresentationSpec,
    QueryDiagnostic, StoryControls, StoryEventLog, StoryFixture, StoryPreset, StoryQuery,
    TextDirection, ThemeMode, ViewportPreset, parse_control_value,
};

use crate::controller::{DynStoryInstance, StoryInstance, now_timestamp_ms};
use crate::story::ErasedStory;

/// Explicit GPU-safe hex color tokens for story canvases (Light/Dark), shared 1:1 between
/// DOM and GPU hosts. Contains zero CSS custom properties or site aliases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoryTokens {
    pub stage_bg: &'static str,
    pub surface: &'static str,
    pub surface_subtle: &'static str,
    pub border: &'static str,
    pub text: &'static str,
    pub text_muted: &'static str,
    pub primary_bg: &'static str,
    pub primary_text: &'static str,
    pub primary_border: &'static str,
    pub secondary_bg: &'static str,
    pub secondary_text: &'static str,
    pub secondary_border: &'static str,
    pub highlight_bg: &'static str,
    pub backdrop_bg: &'static str,
    pub danger: &'static str,
}

impl StoryTokens {
    /// Light theme tokens.
    pub const LIGHT: Self = Self {
        stage_bg: "#ffffff",
        surface: "#ffffff",
        surface_subtle: "#f4f4f5",
        border: "#d4d4d8",
        text: "#171717",
        text_muted: "#525252",
        primary_bg: "#18181b",
        primary_text: "#fafafa",
        primary_border: "#18181b",
        secondary_bg: "#f4f4f5",
        secondary_text: "#18181b",
        secondary_border: "#d4d4d8",
        highlight_bg: "#e4e4e7",
        backdrop_bg: "rgba(0, 0, 0, 0.5)",
        danger: "#dc2626",
    };

    /// Dark theme tokens.
    pub const DARK: Self = Self {
        stage_bg: "#0d0d0d",
        surface: "#141414",
        surface_subtle: "#27272a",
        border: "#3f3f46",
        text: "#f2f2f2",
        text_muted: "#b3b3b3",
        primary_bg: "#f5f5f5",
        primary_text: "#18181b",
        primary_border: "#f5f5f5",
        secondary_bg: "#27272a",
        secondary_text: "#f2f2f2",
        secondary_border: "#3f3f46",
        highlight_bg: "#3f3f46",
        backdrop_bg: "rgba(0, 0, 0, 0.5)",
        danger: "#f87171",
    };

    /// Resolves tokens for `theme` (`System` resolves to Light).
    pub const fn for_theme(theme: ThemeMode) -> Self {
        match theme {
            ThemeMode::Dark => Self::DARK,
            ThemeMode::Light | ThemeMode::System => Self::LIGHT,
        }
    }
}

/// Applies a parsed [`StoryQuery`] to a plain-Rust story instance. This is the single shared
/// query applicator used by `StoryContext`, `<StoryStage>`, `<StoryWorkbench>`, and verification.
///
/// Precedence: `fixture` beats `preset` (with a diagnostic). In [`EmbedMode::Full`] a `fixture`
/// is honored only when `query.debug` is set; [`EmbedMode::Preview`] always honors it.
pub fn apply_query_to_story_instance(
    story: &ErasedStory,
    inst: &mut dyn DynStoryInstance,
    query: &StoryQuery,
    embed: EmbedMode,
) -> Vec<QueryDiagnostic> {
    let mut diagnostics = Vec::new();

    let mut fixture_id: Option<&str> = query.fixture.as_deref();
    if fixture_id.is_some() && embed == EmbedMode::Full && !query.debug {
        diagnostics.push(QueryDiagnostic::new(
            "fixture",
            "fixture ignored in full embed mode unless debug is enabled",
        ));
        fixture_id = None;
    }
    if fixture_id.is_some() && query.preset.is_some() {
        diagnostics.push(QueryDiagnostic::new(
            "preset",
            "preset ignored because fixture takes precedence",
        ));
    }

    let mut fixture_applied = false;
    if let Some(fid) = fixture_id {
        match story.fixtures().iter().find(|f| f.id == fid) {
            Some(fixture) => match inst.apply_fixture(fixture) {
                Ok(()) => fixture_applied = true,
                Err(err) => diagnostics.push(QueryDiagnostic::new("fixture", err.to_string())),
            },
            None => diagnostics.push(QueryDiagnostic::new(
                "fixture",
                format!("unknown fixture '{fid}'"),
            )),
        }
    }

    if !fixture_applied && let Some(preset_id) = &query.preset {
        match story.presets().iter().find(|p| p.id == *preset_id) {
            Some(preset) => {
                if let Err(err) = inst.apply_preset(preset) {
                    diagnostics.push(QueryDiagnostic::new("preset", err.to_string()));
                }
            }
            None => diagnostics.push(QueryDiagnostic::new(
                "preset",
                format!("unknown preset '{preset_id}'"),
            )),
        }
    }

    if let Some(sub_key) = &query.substory {
        match story
            .meta()
            .substories
            .iter()
            .find(|m| m.key == sub_key.as_str())
        {
            Some(meta) => inst.select_substory(Some(meta.key)),
            None => diagnostics.push(QueryDiagnostic::new(
                "substory",
                format!("unknown substory '{sub_key}'"),
            )),
        }
    }

    if query.theme.is_some() || query.direction.is_some() || query.viewport.is_some() {
        let mut pres = inst.presentation();
        if let Some(theme) = query.theme {
            pres.theme = theme;
        }
        if let Some(dir) = query.direction {
            pres.direction = dir;
        }
        if let Some(vp) = query.viewport {
            pres.viewport = vp;
        }
        inst.set_presentation(pres);
    }

    if !query.knobs.is_empty() {
        let specs = inst.control_specs().to_vec();
        let current_values = inst.control_values();
        for (key, raw) in &query.knobs {
            let Some(spec) = specs.iter().find(|s| s.key == *key) else {
                diagnostics.push(QueryDiagnostic::new(
                    format!("k.{key}"),
                    format!("unknown control '{key}'"),
                ));
                continue;
            };
            match parse_control_value(spec, raw) {
                Ok(val) => {
                    if current_values.get(key) != Some(&val)
                        && let Err(err) = inst.set_control_value(key, val)
                    {
                        diagnostics.push(QueryDiagnostic::new(format!("k.{key}"), err.to_string()));
                    }
                }
                Err(err) => {
                    diagnostics.push(QueryDiagnostic::new(format!("k.{key}"), err.to_string()));
                }
            }
        }
    }

    diagnostics
}

/// Shared handle to a live [`DynStoryInstance`] with an optional Dioxus revision [`Signal`].
///
/// When constructed without a `Signal` (`StoryContext::headless`), all mutations execute
/// purely in Rust without touching the Dioxus reactive runtime.
#[derive(Clone)]
pub struct StoryContext {
    instance: Rc<RefCell<Box<dyn DynStoryInstance>>>,
    rev: Option<Signal<u64>>,
    mount_epoch: Option<Signal<u64>>,
    headless_epoch: Rc<Cell<u64>>,
}

impl PartialEq for StoryContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.instance, &other.instance)
            && self.rev == other.rev
            && self.mount_epoch == other.mount_epoch
    }
}

impl StoryContext {
    /// Wraps a boxed [`DynStoryInstance`] with an optional reactive revision signal.
    pub fn new(instance: Box<dyn DynStoryInstance>, rev: Option<Signal<u64>>) -> Self {
        Self {
            instance: Rc::new(RefCell::new(instance)),
            rev,
            mount_epoch: None,
            headless_epoch: Rc::new(Cell::new(0)),
        }
    }

    /// Attaches a reactive mount-epoch signal (bumped to force a real component remount).
    pub fn with_mount_epoch(mut self, epoch: Option<Signal<u64>>) -> Self {
        self.mount_epoch = epoch;
        self
    }

    /// Creates a headless `StoryContext` with no Dioxus `Signal` attached.
    pub fn headless(instance: Box<dyn DynStoryInstance>) -> Self {
        Self::new(instance, None)
    }

    /// Creates a `StoryContext` from an already-shared instance cell.
    pub fn from_shared(
        instance: Rc<RefCell<Box<dyn DynStoryInstance>>>,
        rev: Option<Signal<u64>>,
    ) -> Self {
        Self {
            instance,
            rev,
            mount_epoch: None,
            headless_epoch: Rc::new(Cell::new(0)),
        }
    }

    /// Reads the mount epoch (subscribing the calling component when signal-backed).
    pub fn mount_epoch(&self) -> u64 {
        match self.mount_epoch {
            Some(sig) => *sig.read(),
            None => self.headless_epoch.get(),
        }
    }

    /// Bumps the mount epoch so `<StoryStage>` unmounts and remounts the story subtree.
    ///
    /// Must only be called from event callbacks or imperative drivers, never during render.
    pub fn bump_mount_epoch(&self) {
        match self.mount_epoch {
            Some(mut sig) => {
                let next = sig.peek().wrapping_add(1);
                sig.set(next);
            }
            None => self.headless_epoch.set(self.headless_epoch.get().wrapping_add(1)),
        }
    }

    /// Reads the reactive revision counter (subscribing the calling component when present).
    pub fn revision(&self) -> u64 {
        self.rev.map(|sig| *sig.read()).unwrap_or(0)
    }

    /// Bumps the revision counter when attached to a Dioxus `Signal`.
    ///
    /// Must only be called from event callbacks or explicit imperative drivers, never during render.
    pub fn bump(&self) {
        if let Some(mut sig) = self.rev {
            let next = sig.peek().wrapping_add(1);
            sig.set(next);
        }
    }

    /// Borrows the underlying [`DynStoryInstance`] immutably for inspection.
    pub fn with_instance<R>(&self, f: impl FnOnce(&dyn DynStoryInstance) -> R) -> R {
        let guard = self.instance.borrow();
        f(guard.as_ref())
    }

    /// Attempts to mutably borrow the underlying [`DynStoryInstance`].
    pub fn try_borrow_instance_mut(
        &self,
    ) -> Result<RefMut<'_, Box<dyn DynStoryInstance>>, BorrowMutError> {
        self.instance.try_borrow_mut()
    }

    /// Renders the story element using this context.
    pub fn render(&self) -> Element {
        let guard = self.instance.borrow();
        guard.render_with(self)
    }

    /// Renders the story element using this context and an explicit `theme`.
    pub fn render_with_theme(&self, theme: ThemeMode) -> Element {
        let guard = self.instance.borrow();
        guard.render_with_theme(self, theme)
    }

    /// Snapshots the read-only state inspector key/value pairs.
    pub fn inspect_state(&self) -> Vec<(String, String)> {
        self.instance.borrow().inspect_state()
    }

    /// Renders RSX codegen via the typed codegen callback or the `fallback` template.
    pub fn render_codegen(
        &self,
        fallback: Option<&CodegenTemplate>,
        include_defaults: bool,
    ) -> String {
        self.instance
            .borrow()
            .render_codegen(fallback, include_defaults)
    }

    /// Renders styled RSX codegen (retaining `class` and `style`) when registered, falling
    /// back to [`StoryContext::render_codegen`].
    pub fn render_styled_codegen(
        &self,
        fallback: Option<&CodegenTemplate>,
        include_defaults: bool,
    ) -> String {
        self.instance
            .borrow()
            .render_styled_codegen(fallback, include_defaults)
    }

    /// Records a general event in the story's bounded event log and bumps revision.
    pub fn record_event(
        &self,
        kind: EventKind,
        name: impl Into<String>,
        detail: impl Into<String>,
    ) {
        let detail_str = detail.into();
        let detail_opt = (!detail_str.is_empty()).then_some(detail_str);
        let mut mutated = false;
        if let Ok(mut guard) = self.instance.try_borrow_mut() {
            guard
                .event_log_mut()
                .record(now_timestamp_ms(), kind, name, detail_opt);
            mutated = true;
        }
        if mutated {
            self.bump();
        }
    }

    /// Records a state-transition event (`before` -> `after`) and bumps revision.
    pub fn record_transition(
        &self,
        event_name: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
        detail: impl Into<String>,
    ) {
        let detail_str = detail.into();
        let detail_opt = (!detail_str.is_empty()).then_some(detail_str);
        let mut mutated = false;
        if let Ok(mut guard) = self.instance.try_borrow_mut() {
            guard.event_log_mut().record_transition(
                now_timestamp_ms(),
                event_name,
                before,
                after,
                detail_opt,
            );
            mutated = true;
        }
        if mutated {
            self.bump();
        }
    }

    /// Clears all entries from the story's event log and bumps revision.
    pub fn clear_events(&self) {
        let mut mutated = false;
        if let Ok(mut guard) = self.instance.try_borrow_mut() {
            guard.event_log_mut().clear();
            mutated = true;
        }
        if mutated {
            self.bump();
        }
    }

    /// Validates and updates a single control value, bumping revision on success.
    pub fn set_control(&self, key: &str, value: ControlValue) -> Result<(), ControlError> {
        let res = {
            let mut guard = self.instance.borrow_mut();
            guard.set_control_value(key, value)
        };
        if res.is_ok() {
            self.bump();
        }
        res
    }

    /// Parses a raw string according to the control's [`storycore::ControlSpec`] and applies it.
    pub fn parse_and_set_control(&self, key: &str, raw: &str) -> Result<(), ControlError> {
        let parsed = {
            let guard = self.instance.borrow();
            let spec = guard
                .control_specs()
                .iter()
                .find(|s| s.key == key)
                .ok_or_else(|| ControlError::UnknownControl {
                    key: String::from(key),
                })?;
            parse_control_value(spec, raw)?
        };
        self.set_control(key, parsed)
    }

    /// Applies a [`StoryPreset`] atomically and bumps revision on success.
    pub fn apply_preset(&self, preset: &StoryPreset) -> Result<(), ControlError> {
        let res = {
            let mut guard = self.instance.borrow_mut();
            guard.apply_preset(preset)
        };
        if res.is_ok() {
            self.bump_mount_epoch();
            self.bump();
        }
        res
    }

    /// Runs the story's runtime-reset callback so live mirrored fields resync after a remount.
    pub fn sync_runtime_after_remount(&self) {
        self.instance.borrow_mut().sync_runtime_after_remount();
    }

    /// Applies a [`StoryFixture`] atomically, bumping the mount epoch and revision on success.
    pub fn apply_fixture(&self, fixture: &StoryFixture) -> Result<(), ControlError> {
        let res = {
            let mut guard = self.instance.borrow_mut();
            guard.apply_fixture(fixture)
        };
        if res.is_ok() {
            self.bump_mount_epoch();
            self.bump();
        }
        res
    }

    /// Selects or clears the active substory capture key and bumps revision.
    pub fn select_substory(&self, key: Option<&'static str>) {
        {
            let mut guard = self.instance.borrow_mut();
            guard.select_substory(key);
        }
        self.bump();
    }

    /// Updates the stage presentation framing and bumps revision.
    pub fn set_presentation(&self, pres: PresentationSpec) {
        {
            let mut guard = self.instance.borrow_mut();
            guard.set_presentation(pres);
        }
        self.bump();
    }

    /// Invokes a named action hook registered on the story and bumps revision on success.
    pub fn invoke_action(&self, action_id: &str) -> Result<(), String> {
        let res = {
            let mut guard = self.instance.borrow_mut();
            guard.invoke_action(action_id)
        };
        if res.is_ok() {
            self.bump();
        }
        res
    }

    /// Resets opted-in controls back to default values and bumps revision.
    pub fn reset_controls(&self) {
        {
            let mut guard = self.instance.borrow_mut();
            guard.reset_controls();
        }
        self.bump();
    }

    /// Applies a parsed [`StoryQuery`] (fixture, preset, substory, presentation, and `k.*` knobs)
    /// through [`apply_query_to_story_instance`], returning non-fatal diagnostics.
    pub fn apply_query(
        &self,
        story: &ErasedStory,
        query: &StoryQuery,
        embed: EmbedMode,
    ) -> Vec<QueryDiagnostic> {
        let diagnostics = {
            let mut guard = self.instance.borrow_mut();
            apply_query_to_story_instance(story, guard.as_mut(), query, embed)
        };
        self.bump_mount_epoch();
        self.bump();
        diagnostics
    }

    /// Serializes the current story state into a [`StoryQuery`].
    pub fn to_query(&self, story_slug: &str, embed: EmbedMode) -> StoryQuery {
        self.to_query_with_options(story_slug, embed, true, false)
    }

    /// Serializes the current story state into a [`StoryQuery`], optionally omitting `theme`
    /// (controlled hosts) and setting `debug`.
    pub fn to_query_with_options(
        &self,
        story_slug: &str,
        embed: EmbedMode,
        include_theme: bool,
        debug: bool,
    ) -> StoryQuery {
        let guard = self.instance.borrow();
        let pres = guard.presentation();
        let specs = guard.control_specs();
        let values = guard.control_values();

        let mut query = StoryQuery::new().with_embed(embed).with_debug(debug);
        if !story_slug.is_empty() {
            query = query.with_story(story_slug);
        }
        if let Some(fixture) = guard.active_fixture() {
            query = query.with_fixture(fixture);
        } else if let Some(preset) = guard.active_preset() {
            query = query.with_preset(preset);
        }
        if let Some(sub) = guard.active_substory() {
            query = query.with_substory(sub);
        }
        if include_theme && pres.theme != ThemeMode::default() {
            query = query.with_theme(pres.theme);
        }
        if pres.direction != TextDirection::default() {
            query = query.with_direction(pres.direction);
        }
        if pres.viewport != ViewportPreset::default() {
            query = query.with_viewport(pres.viewport);
        }

        for spec in specs {
            if let Some(val) = values.get(&spec.key)
                && val != &spec.default_value
            {
                query = query.with_knob(spec.key.clone(), val.to_query_string());
            }
        }

        query
    }
}

/// Typed render context passed to a story's render function.
///
/// Provides safe typed mutation of the live [`StoryInstance<S>`] from event handlers
/// via [`StoryRenderCtx::update_state`].
pub struct StoryRenderCtx<S: StoryControls + Clone + 'static> {
    story: StoryContext,
    theme: ThemeMode,
    _marker: PhantomData<S>,
}

impl<S: StoryControls + Clone + 'static> Clone for StoryRenderCtx<S> {
    fn clone(&self) -> Self {
        Self {
            story: self.story.clone(),
            theme: self.theme,
            _marker: PhantomData,
        }
    }
}

impl<S: StoryControls + Clone + 'static> StoryRenderCtx<S> {
    /// Creates a typed render context wrapping `story` with an explicit render-time `theme`.
    pub fn new(story: StoryContext, theme: ThemeMode) -> Self {
        Self {
            story,
            theme,
            _marker: PhantomData,
        }
    }

    /// Returns the resolved render-time theme (never registers Dioxus hooks).
    pub fn theme(&self) -> ThemeMode {
        self.theme
    }

    /// Returns the explicit Light/Dark [`StoryTokens`] for the render-time theme.
    pub fn tokens(&self) -> StoryTokens {
        StoryTokens::for_theme(self.theme)
    }

    /// Returns the underlying untyped [`StoryContext`].
    pub fn story(&self) -> &StoryContext {
        &self.story
    }

    /// Mutates the live story state `S` and event log from an event callback,
    /// then bumps the reactive revision signal.
    pub fn update_state<F>(&self, f: F)
    where
        F: FnOnce(&mut S, &mut StoryEventLog),
    {
        let mut updated = false;
        if let Ok(mut guard) = self.story.try_borrow_instance_mut()
            && let Some(inst) = guard.as_any_mut().downcast_mut::<StoryInstance<S>>()
        {
            let (state, log) = inst.state_and_log_mut();
            f(state, log);
            updated = true;
        }
        if updated {
            self.story.bump();
        }
    }

    /// Records a general event in the story's bounded event log.
    pub fn record_event(
        &self,
        kind: EventKind,
        name: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.story.record_event(kind, name, detail);
    }

    /// Records a state-transition event (`before` -> `after`).
    pub fn record_transition(
        &self,
        event_name: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.story
            .record_transition(event_name, before, after, detail);
    }
}

/// Attempts to consume the ambient [`StoryContext`] provided by an ancestor `<StoryStage>`
/// or `<StoryWorkbench>`.
pub fn try_use_story_context() -> Option<StoryContext> {
    try_consume_context::<StoryContext>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::prelude::*;
    use storycore::StoryControls;

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storycore")]
    struct CounterState {
        #[story(control(label = "Step", min = 1, max = 10))]
        step: i32,
        #[story(control(label = "Label"))]
        label: String,
        /// Unmarked runtime field.
        total: i32,
    }

    impl Default for CounterState {
        fn default() -> Self {
            Self {
                step: 1,
                label: String::from("Count"),
                total: 0,
            }
        }
    }

    #[test]
    fn render_ctx_update_state_mutates_marked_and_unmarked_fields_and_logs() {
        let inst = StoryInstance::new(
            CounterState::default(),
            Rc::new(|state, _ctx| {
                rsx! {
                    div { "{state.label}: {state.total}" }
                }
            }),
        );
        let ctx = StoryContext::headless(Box::new(inst));
        let render_ctx = StoryRenderCtx::<CounterState>::new(ctx.clone(), ThemeMode::Light);

        render_ctx.update_state(|state, log| {
            let before = state.total.to_string();
            state.step = 3;
            state.total += state.step;
            let after = state.total.to_string();
            log.record_transition(0, "increment", before, after, Some(String::from("by 3")));
        });

        ctx.with_instance(|inst| {
            let vals = inst.control_values();
            assert_eq!(vals.get("step"), Some(&ControlValue::Integer(3)));
            let concrete = inst
                .as_any()
                .downcast_ref::<StoryInstance<CounterState>>()
                .expect("downcast");
            assert_eq!(concrete.state().total, 3);
            let last = inst.event_log().last().expect("event logged");
            assert_eq!(last.kind, EventKind::StateTransition);
            assert_eq!(last.name, "increment");
            assert_eq!(last.state_before.as_deref(), Some("0"));
            assert_eq!(last.state_after.as_deref(), Some("3"));
            assert_eq!(last.detail.as_deref(), Some("by 3"));
        });
    }

    #[test]
    fn context_parse_and_set_control_and_event_helpers() {
        let inst = StoryInstance::new(
            CounterState::default(),
            Rc::new(|_state, _ctx| rsx! { div {} }),
        );
        let ctx = StoryContext::headless(Box::new(inst));

        ctx.parse_and_set_control("step", "5").expect("parse step");
        assert!(ctx.parse_and_set_control("step", "99").is_err());
        assert!(ctx.parse_and_set_control("missing", "1").is_err());

        ctx.record_event(EventKind::Interaction, "hover", "enter");
        ctx.record_transition("open", "closed", "open", "");
        ctx.with_instance(|inst| {
            assert_eq!(inst.control_values().get("step"), Some(&ControlValue::Integer(5)));
            assert_eq!(inst.event_log().len(), 3);
            let last = inst.event_log().last().unwrap();
            assert_eq!(last.detail, None);
            assert_eq!(last.state_after.as_deref(), Some("open"));
        });

        ctx.clear_events();
        ctx.with_instance(|inst| assert!(inst.event_log().is_empty()));
    }
}
