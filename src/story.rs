//! Typed story builder, type-erased [`ErasedStory`], and searchable [`StoryCatalog`].

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::Element;
use storycore::{
    CodegenTemplate, ControlSpec, PresentationSpec, StoryControls, StoryEntryMeta, StoryEventLog,
    StoryFixture, StoryParityControl, StoryParityEntry, StoryParityFixture, StoryParityPreset,
    StoryPreset, StoryProvenance, StoryScenario,
};

use crate::context::StoryRenderCtx;
use crate::controller::{
    DynStoryInstance, StoryActionHandler, StoryCodegenFn, StoryFixtureInit, StoryInspectFn,
    StoryInstance, StoryRenderFn, StoryRuntimeResetFn,
};

/// Paired live Dioxus renderer and dynamic headless + styled RSX codegen callbacks produced
/// from a single [`crate::story_rsx!`] source of truth.
pub struct StoryView<S: StoryControls + Clone + 'static> {
    /// Live Dioxus stage render callback.
    pub render: StoryRenderFn<S>,
    /// Dynamic headless RSX codegen callback (`&S`, `include_defaults`).
    pub codegen: StoryCodegenFn<S>,
    /// Optional dynamic styled RSX codegen callback retaining `class` and `style` props.
    pub styled_codegen: Option<StoryCodegenFn<S>>,
}

impl<S: StoryControls + Clone + 'static> Clone for StoryView<S> {
    fn clone(&self) -> Self {
        Self {
            render: Rc::clone(&self.render),
            codegen: Rc::clone(&self.codegen),
            styled_codegen: self.styled_codegen.clone(),
        }
    }
}

impl<S: StoryControls + Clone + 'static> StoryView<S> {
    /// Constructs a `StoryView` from paired render and codegen callbacks.
    pub fn new(
        render: impl Fn(&S, &StoryRenderCtx<S>) -> Element + 'static,
        codegen: impl Fn(&S, bool) -> String + 'static,
    ) -> Self {
        Self {
            render: Rc::new(render),
            codegen: Rc::new(codegen),
            styled_codegen: None,
        }
    }

    /// Attaches a styled RSX codegen callback retaining `class` and `style` props.
    pub fn with_styled_codegen(mut self, f: impl Fn(&S, bool) -> String + 'static) -> Self {
        self.styled_codegen = Some(Rc::new(f));
        self
    }

    /// Evaluates the headless RSX codegen callback for `state`.
    pub fn render_codegen(&self, state: &S, include_defaults: bool) -> String {
        (self.codegen)(state, include_defaults)
    }

    /// Evaluates the styled RSX codegen callback for `state`, falling back to
    /// [`StoryView::render_codegen`] when none is attached.
    pub fn render_styled_codegen(&self, state: &S, include_defaults: bool) -> String {
        match &self.styled_codegen {
            Some(f) => f(state, include_defaults),
            None => self.render_codegen(state, include_defaults),
        }
    }
}

/// Strongly-typed story builder capturing state `S`, presets, scenarios, codegen, and actions.
pub struct TypedStory<S: StoryControls + Clone + 'static> {
    meta: StoryEntryMeta,
    initial_state: S,
    presets: Vec<StoryPreset>,
    scenarios: Vec<StoryScenario>,
    codegen: Option<CodegenTemplate>,
    default_presentation: PresentationSpec,
    actions: BTreeMap<String, StoryActionHandler<S>>,
    fixtures: Vec<StoryFixture>,
    fixture_inits: BTreeMap<String, StoryFixtureInit<S>>,
    typed_codegen: Option<StoryCodegenFn<S>>,
    styled_codegen: Option<StoryCodegenFn<S>>,
    state_inspector: Option<StoryInspectFn<S>>,
    runtime_reset: Option<StoryRuntimeResetFn<S>>,
    render_fn: StoryRenderFn<S>,
}

impl<S: StoryControls + Clone + 'static> TypedStory<S> {
    /// Creates a new `TypedStory` with metadata, initial state, and a render callback.
    pub fn new(
        meta: StoryEntryMeta,
        initial_state: S,
        render_fn: impl Fn(&S, &StoryRenderCtx<S>) -> Element + 'static,
    ) -> Self {
        Self {
            meta,
            initial_state,
            presets: Vec::new(),
            scenarios: Vec::new(),
            codegen: None,
            default_presentation: PresentationSpec::default(),
            actions: BTreeMap::new(),
            fixtures: Vec::new(),
            fixture_inits: BTreeMap::new(),
            typed_codegen: None,
            styled_codegen: None,
            state_inspector: None,
            runtime_reset: None,
            render_fn: Rc::new(render_fn),
        }
    }

    /// Creates a new `TypedStory` from metadata, initial state, and a single-source [`StoryView`],
    /// wiring live stage rendering and dynamic headless + styled RSX codegen.
    pub fn from_view(meta: StoryEntryMeta, initial_state: S, view: StoryView<S>) -> Self {
        Self {
            meta,
            initial_state,
            presets: Vec::new(),
            scenarios: Vec::new(),
            codegen: None,
            default_presentation: PresentationSpec::default(),
            actions: BTreeMap::new(),
            fixtures: Vec::new(),
            fixture_inits: BTreeMap::new(),
            typed_codegen: Some(view.codegen),
            styled_codegen: view.styled_codegen,
            state_inspector: None,
            runtime_reset: None,
            render_fn: view.render,
        }
    }

    /// Attaches a typed RSX codegen callback (`&S`, `include_defaults`).
    pub fn with_typed_codegen(mut self, f: impl Fn(&S, bool) -> String + 'static) -> Self {
        self.typed_codegen = Some(Rc::new(f));
        self
    }

    /// Attaches a typed styled RSX codegen callback (`&S`, `include_defaults`).
    pub fn with_styled_codegen(mut self, f: impl Fn(&S, bool) -> String + 'static) -> Self {
        self.styled_codegen = Some(Rc::new(f));
        self
    }

    /// Attaches a read-only state inspector producing `(key, value)` rows.
    pub fn with_state_inspector(
        mut self,
        f: impl Fn(&S) -> Vec<(String, String)> + 'static,
    ) -> Self {
        self.state_inspector = Some(Rc::new(f));
        self
    }

    /// Attaches a runtime-reset callback executed on every remount (preset apply, fixture
    /// apply, remount control edit, Full Reset) to resync live mirrored fields.
    pub fn with_runtime_reset(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.runtime_reset = Some(Rc::new(f));
        self
    }

    /// Registers a hidden capture fixture with a typed `RuntimeInit` applier.
    pub fn with_fixture(
        mut self,
        fixture: StoryFixture,
        init: impl Fn(&mut S) + 'static,
    ) -> Self {
        self.fixture_inits
            .insert(fixture.id.clone(), Rc::new(init));
        self.fixtures.push(fixture);
        self
    }

    /// Registers multiple fixtures with their typed initializers.
    pub fn with_fixtures(
        mut self,
        fixtures: impl IntoIterator<Item = (StoryFixture, Rc<dyn Fn(&mut S)>)>,
    ) -> Self {
        for (fixture, init) in fixtures {
            self.fixture_inits.insert(fixture.id.clone(), init);
            self.fixtures.push(fixture);
        }
        self
    }

    /// Appends a single named preset.
    pub fn with_preset(mut self, preset: StoryPreset) -> Self {
        self.presets.push(preset);
        self
    }

    /// Appends multiple named presets.
    pub fn with_presets(mut self, presets: impl IntoIterator<Item = StoryPreset>) -> Self {
        self.presets.extend(presets);
        self
    }

    /// Appends a single verification scenario.
    pub fn with_scenario(mut self, scenario: StoryScenario) -> Self {
        self.scenarios.push(scenario);
        self
    }

    /// Appends multiple verification scenarios.
    pub fn with_scenarios(mut self, scenarios: impl IntoIterator<Item = StoryScenario>) -> Self {
        self.scenarios.extend(scenarios);
        self
    }

    /// Attaches an RSX codegen template.
    pub fn with_codegen(mut self, template: CodegenTemplate) -> Self {
        self.codegen = Some(template);
        self
    }

    /// Registers a named interactive/verification action hook.
    pub fn with_action(
        mut self,
        id: impl Into<String>,
        handler: impl Fn(&mut S, &mut StoryEventLog) -> Result<(), String> + 'static,
    ) -> Self {
        self.actions.insert(id.into(), Rc::new(handler));
        self
    }

    /// Sets the default stage presentation framing.
    pub fn with_default_presentation(mut self, presentation: PresentationSpec) -> Self {
        self.default_presentation = presentation;
        self
    }

    /// Type-erases this story into a cloneable [`ErasedStory`] for catalogs and components.
    pub fn erase(self) -> ErasedStory {
        let control_specs = self.initial_state.control_specs();
        let substories = self.meta.substories;
        let initial_state = self.initial_state;
        let default_presentation = self.default_presentation;
        let actions = self.actions;
        let render_fn = self.render_fn;
        let fixture_inits = self.fixture_inits;
        let typed_codegen = self.typed_codegen;
        let styled_codegen = self.styled_codegen;
        let state_inspector = self.state_inspector;
        let runtime_reset = self.runtime_reset;

        let factory: Box<dyn Fn() -> Box<dyn DynStoryInstance>> = Box::new(move || {
            Box::new(
                StoryInstance::new(initial_state.clone(), Rc::clone(&render_fn))
                    .with_substories(substories)
                    .with_presentation(default_presentation)
                    .with_actions(actions.clone())
                    .with_fixture_inits(fixture_inits.clone())
                    .with_typed_codegen(typed_codegen.clone())
                    .with_styled_codegen(styled_codegen.clone())
                    .with_state_inspector(state_inspector.clone())
                    .with_runtime_reset(runtime_reset.clone()),
            )
        });

        ErasedStory {
            inner: Rc::new(ErasedStoryInner {
                meta: self.meta,
                control_specs,
                presets: self.presets,
                fixtures: self.fixtures,
                scenarios: self.scenarios,
                codegen: self.codegen,
                default_presentation,
                factory,
            }),
        }
    }
}

struct ErasedStoryInner {
    meta: StoryEntryMeta,
    control_specs: Vec<ControlSpec>,
    presets: Vec<StoryPreset>,
    fixtures: Vec<StoryFixture>,
    scenarios: Vec<StoryScenario>,
    codegen: Option<CodegenTemplate>,
    default_presentation: PresentationSpec,
    factory: Box<dyn Fn() -> Box<dyn DynStoryInstance>>,
}

/// Type-erased, cheaply cloneable story entry suitable for Dioxus `#[component]` props.
///
/// Equality compares metadata slug and underlying pointer identity.
#[derive(Clone)]
pub struct ErasedStory {
    inner: Rc<ErasedStoryInner>,
}

impl PartialEq for ErasedStory {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner) || self.inner.meta.slug == other.inner.meta.slug
    }
}

impl ErasedStory {
    /// Returns the static catalog metadata for this story.
    pub fn meta(&self) -> &StoryEntryMeta {
        &self.inner.meta
    }

    /// Returns the story's unique slug identifier.
    pub fn slug(&self) -> &'static str {
        self.inner.meta.slug
    }

    /// Returns the control specifications exposed by this story.
    pub fn control_specs(&self) -> &[ControlSpec] {
        &self.inner.control_specs
    }

    /// Returns the presets registered on this story.
    pub fn presets(&self) -> &[StoryPreset] {
        &self.inner.presets
    }

    /// Returns hidden capture fixtures (never shown in the user-facing sidebar tree).
    pub fn fixtures(&self) -> &[StoryFixture] {
        &self.inner.fixtures
    }

    /// Returns the registered codegen template, or a default `rsx_element(component_name)`.
    pub fn effective_codegen(&self) -> CodegenTemplate {
        self.inner
            .codegen
            .clone()
            .unwrap_or_else(|| CodegenTemplate::rsx_element(self.inner.meta.component_name))
    }

    /// Returns the verification scenarios registered on this story.
    pub fn scenarios(&self) -> &[StoryScenario] {
        &self.inner.scenarios
    }

    /// Returns the optional RSX codegen template.
    pub fn codegen(&self) -> Option<&CodegenTemplate> {
        self.inner.codegen.as_ref()
    }

    /// Returns the default stage presentation framing.
    pub fn default_presentation(&self) -> PresentationSpec {
        self.inner.default_presentation
    }

    /// Constructs a fresh, isolated [`DynStoryInstance`] for mounting or headless verification.
    pub fn instantiate(&self) -> Box<dyn DynStoryInstance> {
        (self.inner.factory)()
    }

    /// Builds a [`StoryProvenance`] record for `<StoryStage>` / `<StorySubstory>` attributes.
    pub fn provenance(
        &self,
        substory: Option<&str>,
        preset: Option<&str>,
    ) -> StoryProvenance {
        let mut prov = StoryProvenance::here(
            self.inner.meta.slug,
            self.inner.meta.component_name,
            self.inner.meta.source_file,
            self.inner.meta.source_line,
            0,
        );
        if let Some(sub) = substory
            && !sub.is_empty()
        {
            prov = prov.with_substory_key(sub);
        }
        if let Some(pre) = preset
            && !pre.is_empty()
        {
            prov = prov.with_preset_id(pre);
        }
        prov
    }
}

/// Ordered collection of type-erased stories with slug lookup and search/category filtering.
#[derive(Clone, Default, PartialEq)]
pub struct StoryCatalog {
    stories: Vec<ErasedStory>,
}

impl StoryCatalog {
    /// Creates an empty `StoryCatalog`.
    pub fn new() -> Self {
        Self {
            stories: Vec::new(),
        }
    }

    /// Appends a single story to the catalog.
    pub fn with_story(mut self, story: ErasedStory) -> Self {
        self.stories.push(story);
        self
    }

    /// Appends multiple stories to the catalog.
    pub fn with_stories(mut self, stories: impl IntoIterator<Item = ErasedStory>) -> Self {
        self.stories.extend(stories);
        self
    }

    /// Returns all registered stories in insertion order.
    pub fn stories(&self) -> &[ErasedStory] {
        &self.stories
    }

    /// Looks up a story by exact slug.
    pub fn find(&self, slug: &str) -> Option<&ErasedStory> {
        self.stories.iter().find(|s| s.slug() == slug)
    }

    /// Filters stories by case-insensitive substring query and optional category.
    pub fn filter(&self, query: &str, category: Option<&str>) -> Vec<&ErasedStory> {
        let q = query.trim().to_ascii_lowercase();
        let cat_filter = category.map(str::trim).filter(|c| !c.is_empty());

        self.stories
            .iter()
            .filter(|story| {
                let meta = story.meta();
                if let Some(cat) = cat_filter
                    && !meta.category.eq_ignore_ascii_case(cat)
                {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                meta.slug.to_ascii_lowercase().contains(&q)
                    || meta.title.to_ascii_lowercase().contains(&q)
                    || meta.category.to_ascii_lowercase().contains(&q)
                    || meta.description.to_ascii_lowercase().contains(&q)
                    || meta.component_name.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    /// Returns unique categories in insertion order.
    pub fn categories(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        for story in &self.stories {
            let cat = story.meta().category;
            if !out.contains(&cat) {
                out.push(cat);
            }
        }
        out
    }
}

/// Builds the canonical, deterministic cross-host parity manifest JSON for `catalog`.
///
/// Stories are sorted by slug; `source_file` / `source_line` are deliberately omitted. Each
/// entry records controls, presets, per-fixture post-apply `control_values` + `inspect_state`,
/// and `rsx_default` (`include_defaults = false`) / `rsx_full` (`include_defaults = true`).
pub fn parity_manifest_json(catalog: &StoryCatalog) -> String {
    let mut stories: Vec<&ErasedStory> = catalog.stories().iter().collect();
    stories.sort_by(|a, b| a.slug().cmp(b.slug()));

    let mut entries = Vec::with_capacity(stories.len());
    for story in stories {
        let mut entry = StoryParityEntry::from_meta(story.meta());
        entry.controls = story
            .control_specs()
            .iter()
            .map(StoryParityControl::from_spec)
            .collect();
        entry.presets = story
            .presets()
            .iter()
            .map(StoryParityPreset::from_preset)
            .collect();
        for fixture in story.fixtures() {
            let mut inst = story.instantiate();
            let (control_values, inspect_state) = match inst.apply_fixture(fixture) {
                Ok(()) => (
                    inst.control_values(),
                    inst.inspect_state().into_iter().collect::<BTreeMap<_, _>>(),
                ),
                Err(_) => (BTreeMap::new(), BTreeMap::new()),
            };
            entry.fixtures.push(StoryParityFixture::from_fixture(
                fixture,
                control_values,
                inspect_state,
            ));
        }

        let template = story.effective_codegen();
        let inst = story.instantiate();
        let rsx_default = inst.render_codegen(Some(&template), false);
        let rsx_full = inst.render_codegen(Some(&template), true);

        let mut value = serde_json::to_value(&entry).unwrap_or(serde_json::Value::Null);
        if let Some(obj) = value.as_object_mut() {
            obj.insert("rsx_default".into(), serde_json::Value::String(rsx_default));
            obj.insert("rsx_full".into(), serde_json::Value::String(rsx_full));
        }
        entries.push(value);
    }

    let mut root = serde_json::Map::new();
    root.insert("entries".into(), serde_json::Value::Array(entries));
    serde_json::to_string_pretty(&serde_json::Value::Object(root)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::StoryContext;
    use dioxus::prelude::*;
    use storycore::{
        ControlValue, EmbedMode, StoryControls, StoryQuery, SubstoryMeta, TextDirection, ThemeMode,
        ViewportPreset,
    };

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storycore")]
    struct ButtonState {
        #[story(control(label = "Label", library_value = "Click me"))]
        label: String,
        #[story(control(label = "Disabled"))]
        disabled: bool,
    }

    impl Default for ButtonState {
        fn default() -> Self {
            Self {
                label: String::from("Click me"),
                disabled: false,
            }
        }
    }

    const BUTTON_SUBS: &[SubstoryMeta] = &[
        SubstoryMeta::new("default", "Default", ""),
        SubstoryMeta::new("loading", "Loading", ""),
    ];

    fn make_button_story() -> ErasedStory {
        TypedStory::new(
            StoryEntryMeta {
                slug: "synthetic-button",
                title: "Synthetic Button",
                category: "Actions",
                description: "Interactive button control",
                component_name: "SyntheticButton",
                source_file: "examples/button.rs",
                source_line: 12,
                substories: BUTTON_SUBS,
            },
            ButtonState::default(),
            |state, _ctx| {
                rsx! {
                    button { "{state.label}" }
                }
            },
        )
        .with_preset(
            StoryPreset::new("disabled-loading", "Disabled Loading")
                .with_substory("loading")
                .with_control("disabled", ControlValue::Boolean(true))
                .with_control("label", ControlValue::Text(String::from("Saving..."))),
        )
        .with_codegen(CodegenTemplate::rsx_element("SyntheticButton"))
        .erase()
    }

    fn make_drawer_story() -> ErasedStory {
        TypedStory::new(
            StoryEntryMeta {
                slug: "synthetic-drawer",
                title: "Synthetic Drawer",
                category: "Overlays",
                description: "Slide-over panel",
                component_name: "SyntheticDrawer",
                source_file: "examples/drawer.rs",
                source_line: 24,
                substories: &[],
            },
            (),
            |_state, _ctx| rsx! { div { "drawer" } },
        )
        .erase()
    }

    #[test]
    fn catalog_search_filter_and_provenance() {
        let catalog = StoryCatalog::new()
            .with_story(make_button_story())
            .with_story(make_drawer_story());

        assert_eq!(catalog.stories().len(), 2);
        assert_eq!(catalog.categories(), vec!["Actions", "Overlays"]);
        assert!(catalog.find("synthetic-button").is_some());
        assert!(catalog.find("missing").is_none());

        assert_eq!(catalog.filter("button", None).len(), 1);
        assert_eq!(catalog.filter("panel", None).len(), 1);
        assert_eq!(catalog.filter("", Some("Overlays")).len(), 1);
        assert_eq!(catalog.filter("button", Some("Overlays")).len(), 0);

        let btn = catalog.find("synthetic-button").unwrap();
        let prov = btn.provenance(Some("loading"), Some("disabled-loading"));
        assert_eq!(prov.story_slug, "synthetic-button");
        assert_eq!(prov.substory_key.as_deref(), Some("loading"));
        assert_eq!(prov.preset_id.as_deref(), Some("disabled-loading"));
        assert_eq!(prov.lens_source().as_deref(), Some("examples/button.rs:12"));
    }

    #[test]
    fn query_apply_and_to_query_round_trip() {
        let story = make_button_story();
        let ctx1 = StoryContext::headless(story.instantiate());

        ctx1.apply_preset(&story.presets()[0]).expect("apply preset");
        ctx1.set_presentation(
            PresentationSpec::new()
                .with_theme(ThemeMode::Dark)
                .with_direction(TextDirection::Rtl)
                .with_viewport(ViewportPreset::Mobile),
        );

        let query = ctx1.to_query(story.slug(), EmbedMode::Preview);
        let qs = query.to_query_str();
        let (parsed, parse_diags) = StoryQuery::from_query_str(&qs);
        assert!(parse_diags.is_empty(), "parse_diags: {parse_diags:?}");

        let ctx2 = StoryContext::headless(story.instantiate());
        let apply_diags = ctx2.apply_query(&story, &parsed, EmbedMode::Preview);
        assert!(apply_diags.is_empty(), "apply_diags: {apply_diags:?}");

        ctx2.with_instance(|inst| {
            assert_eq!(inst.active_preset(), Some("disabled-loading"));
            assert_eq!(inst.active_substory(), Some("loading"));
            assert_eq!(inst.presentation().theme, ThemeMode::Dark);
            assert_eq!(inst.presentation().direction, TextDirection::Rtl);
            assert_eq!(inst.presentation().viewport, ViewportPreset::Mobile);
            assert_eq!(
                inst.control_values().get("disabled"),
                Some(&ControlValue::Boolean(true))
            );
            assert_eq!(
                inst.control_values().get("label"),
                Some(&ControlValue::Text(String::from("Saving...")))
            );
        });
    }
}
