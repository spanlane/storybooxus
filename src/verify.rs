//! Headless `VirtualDom` + `dioxus-ssr` verification runner for story suites.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use storycore::{
    ControlError, ControlSpec, ControlValue, EmbedMode, StoryControls, StoryQuery,
    StoryVerifyOutcome, VerifyAssertion, VerifyReport, VerifyStep, audit_rendered_html,
    verify_fixtures_and_queries, verify_presets_and_queries,
};

use crate::components::{InspectorTab, StoryStage, StoryWorkbench};
use crate::context::StoryContext;
use crate::controller::DynStoryInstance;
use crate::story::{ErasedStory, StoryCatalog};

/// Configuration flags controlling what [`run_story_suite`] verifies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyConfig {
    /// Run `storycore::audit_rendered_html` on all SSR-rendered `<StoryStage>` and `<StoryWorkbench>` HTML.
    pub audit_gpu_safe_html: bool,
    /// Mount and render `<StoryWorkbench>` in `EmbedMode::Full` for each story, preset, and substory.
    pub verify_full_workbench: bool,
    /// Mount and render `<StoryStage>` in `EmbedMode::Preview` for each story, preset, and substory.
    pub verify_preview_embed: bool,
    /// Run `storycore::verify_presets_and_queries` URL & CLI query round-trip checks.
    pub check_query_roundtrip: bool,
}

impl Default for VerifyConfig {
    fn default() -> Self {
        Self {
            audit_gpu_safe_html: true,
            verify_full_workbench: true,
            verify_preview_embed: true,
            check_query_roundtrip: true,
        }
    }
}

struct DynControlsAdapter(Box<dyn DynStoryInstance>);

impl StoryControls for DynControlsAdapter {
    fn static_control_specs() -> Vec<ControlSpec>
    where
        Self: Sized,
    {
        Vec::new()
    }

    fn control_specs(&self) -> Vec<ControlSpec> {
        self.0.control_specs().to_vec()
    }

    fn control_values(&self) -> BTreeMap<String, ControlValue> {
        self.0.control_values()
    }

    fn set_control_value(&mut self, key: &str, value: ControlValue) -> Result<(), ControlError> {
        self.0.set_control_value(key, value)
    }

    fn reset_controls(&mut self) {
        self.0.reset_controls();
    }
}

/// Runs headless verification across a slice of [`ErasedStory`] entries:
/// 1. Preset validation & URL/CLI [`StoryQuery`] round-trips (`storycore::verify_presets_and_queries`).
/// 2. Isolated `VirtualDom` + `dioxus_ssr` sweeps of `<StoryStage>` (`EmbedMode::Preview`) and
///    `<StoryWorkbench>` (`EmbedMode::Full`) across base state, all presets, and all substories,
///    checking provenance attributes and GPU-safe HTML/style audit (`storycore::audit_rendered_html`).
/// 3. Interactive `StoryScenario` step execution strictly inside `vdom.in_runtime(|| ...)` followed
///    by `vdom.render_immediate(&mut NoOpMutations)`, SSR audit, and `VerifyAssertion` evaluation.
pub fn run_story_suite(stories: &[ErasedStory], config: &VerifyConfig) -> VerifyReport {
    let mut outcomes = Vec::with_capacity(stories.len());

    for story in stories {
        let mut outcome = if config.check_query_roundtrip {
            verify_presets_and_queries(
                story.slug(),
                story.control_specs(),
                story.meta().substories,
                story.presets(),
                || DynControlsAdapter(story.instantiate()),
            )
        } else {
            let mut o = StoryVerifyOutcome::new(story.slug());
            o.presets_checked = story.presets().len();
            o.substories_checked = story.meta().substories.len();
            o
        };

        // Base render checks
        if config.verify_preview_embed {
            let html = render_stage_ssr(story.clone(), None, None, None);
            check_rendered_html(story, "stage(base)", &html, config.audit_gpu_safe_html, &mut outcome);
        }
        if config.verify_full_workbench {
            for tab in [InspectorTab::Controls, InspectorTab::Code, InspectorTab::Events] {
                let html = render_workbench_ssr(story.clone(), None, tab);
                check_rendered_html(
                    story,
                    &format!("workbench(base,{tab:?})"),
                    &html,
                    config.audit_gpu_safe_html,
                    &mut outcome,
                );
            }
        }

        // Preset sweep
        for preset in story.presets() {
            if config.verify_preview_embed {
                let html = render_stage_ssr(story.clone(), Some(preset.id.clone()), None, None);
                check_rendered_html(
                    story,
                    &format!("stage(preset:{})", preset.id),
                    &html,
                    config.audit_gpu_safe_html,
                    &mut outcome,
                );
            }
            if config.verify_full_workbench {
                let q = StoryQuery::new()
                    .with_story(story.slug())
                    .with_preset(preset.id.clone());
                let html = render_workbench_ssr(story.clone(), Some(q), InspectorTab::Controls);
                check_rendered_html(
                    story,
                    &format!("workbench(preset:{})", preset.id),
                    &html,
                    config.audit_gpu_safe_html,
                    &mut outcome,
                );
            }
        }

        // Fixture sweep (hidden capture fixtures, unified query applicator, Preview embed)
        if config.check_query_roundtrip && !story.fixtures().is_empty() {
            let fx_outcome = verify_fixtures_and_queries(
                story.slug(),
                story.control_specs(),
                story.fixtures(),
                || DynControlsAdapter(story.instantiate()),
            );
            outcome.failures.extend(fx_outcome.failures);
        }
        for fixture in story.fixtures() {
            if config.verify_preview_embed {
                let q = StoryQuery::new()
                    .with_story(story.slug())
                    .with_fixture(fixture.id.clone())
                    .with_embed(EmbedMode::Preview);
                let html = render_stage_ssr(story.clone(), None, None, Some(q));
                check_rendered_html(
                    story,
                    &format!("stage(fixture:{})", fixture.id),
                    &html,
                    config.audit_gpu_safe_html,
                    &mut outcome,
                );
            }
        }

        // Substory sweep
        for sub in story.meta().substories {
            if config.verify_preview_embed {
                let html = render_stage_ssr(story.clone(), None, Some(String::from(sub.key)), None);
                check_rendered_html(
                    story,
                    &format!("stage(substory:{})", sub.key),
                    &html,
                    config.audit_gpu_safe_html,
                    &mut outcome,
                );
            }
            if config.verify_full_workbench {
                let q = StoryQuery::new()
                    .with_story(story.slug())
                    .with_substory(sub.key);
                let html = render_workbench_ssr(story.clone(), Some(q), InspectorTab::Controls);
                check_rendered_html(
                    story,
                    &format!("workbench(substory:{})", sub.key),
                    &html,
                    config.audit_gpu_safe_html,
                    &mut outcome,
                );
            }
        }

        // Scenario execution inside VirtualDom
        for scenario in story.scenarios() {
            outcome.scenarios_checked += 1;
            run_scenario(story, scenario, config.audit_gpu_safe_html, &mut outcome);
        }

        outcomes.push(outcome);
    }

    VerifyReport { outcomes }
}

fn check_rendered_html(
    story: &ErasedStory,
    label: &str,
    html: &str,
    audit_gpu: bool,
    outcome: &mut StoryVerifyOutcome,
) {
    if html.trim().is_empty() {
        outcome
            .failures
            .push(format!("{label}: rendered HTML is empty"));
        return;
    }
    let expected_slug = format!("data-story-slug=\"{}\"", story.slug());
    if !html.contains(&expected_slug) {
        outcome
            .failures
            .push(format!("{label}: missing '{expected_slug}'"));
    }
    let expected_comp = format!("data-lens-component=\"{}\"", story.meta().component_name);
    if !html.contains(&expected_comp) {
        outcome
            .failures
            .push(format!("{label}: missing '{expected_comp}'"));
    }
    if !story.meta().source_file.trim().is_empty()
        && story.meta().source_line >= 1
        && !html.contains("data-lens-source=")
    {
        outcome
            .failures
            .push(format!("{label}: missing 'data-lens-source'"));
    }
    if audit_gpu && let Err(errs) = audit_rendered_html(html) {
        for err in errs {
            outcome
                .failures
                .push(format!("{label}: style_audit error: {err}"));
        }
    }
}

fn render_stage_ssr(
    story: ErasedStory,
    preset: Option<String>,
    substory: Option<String>,
    query: Option<StoryQuery>,
) -> String {
    #[derive(Props, Clone, PartialEq)]
    struct StageHarnessProps {
        story: ErasedStory,
        preset: Option<String>,
        substory: Option<String>,
        query: Option<StoryQuery>,
    }

    fn stage_harness(props: StageHarnessProps) -> Element {
        rsx! {
            StoryStage {
                story: props.story,
                preset: props.preset,
                substory: props.substory,
                query: props.query,
                embed: EmbedMode::Preview,
            }
        }
    }

    let mut vdom = VirtualDom::new_with_props(
        stage_harness,
        StageHarnessProps {
            story,
            preset,
            substory,
            query,
        },
    );
    vdom.rebuild(&mut NoOpMutations);
    dioxus_ssr::render(&vdom)
}

fn render_workbench_ssr(
    story: ErasedStory,
    initial_query: Option<StoryQuery>,
    tab: InspectorTab,
) -> String {
    #[derive(Props, Clone, PartialEq)]
    struct WorkbenchHarnessProps {
        catalog: StoryCatalog,
        initial_query: Option<StoryQuery>,
        tab: InspectorTab,
    }

    fn workbench_harness(props: WorkbenchHarnessProps) -> Element {
        rsx! {
            StoryWorkbench {
                catalog: props.catalog,
                initial_query: props.initial_query,
                embed: Some(EmbedMode::Full),
                initial_tab: props.tab,
            }
        }
    }

    let catalog = StoryCatalog::new().with_story(story);
    let mut vdom = VirtualDom::new_with_props(
        workbench_harness,
        WorkbenchHarnessProps {
            catalog,
            initial_query,
            tab,
        },
    );
    vdom.rebuild(&mut NoOpMutations);
    dioxus_ssr::render(&vdom)
}

#[derive(Clone)]
struct SharedCell(Rc<RefCell<Box<dyn DynStoryInstance>>>);

impl PartialEq for SharedCell {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone)]
struct CtxSlot(Rc<RefCell<Option<StoryContext>>>);

impl PartialEq for CtxSlot {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

fn run_scenario(
    story: &ErasedStory,
    scenario: &storycore::StoryScenario,
    audit_gpu: bool,
    outcome: &mut StoryVerifyOutcome,
) {
    #[derive(Props, Clone, PartialEq)]
    struct ScenarioHarnessProps {
        story: ErasedStory,
        cell: SharedCell,
        slot: CtxSlot,
    }

    fn scenario_harness(props: ScenarioHarnessProps) -> Element {
        let rev = use_signal(|| 0u64);
        let ctx = use_hook(|| {
            let c = StoryContext::from_shared(Rc::clone(&props.cell.0), Some(rev));
            *props.slot.0.borrow_mut() = Some(c.clone());
            c
        });
        rsx! {
            StoryStage {
                story: props.story,
                embed: EmbedMode::Preview,
                context: Some(ctx),
            }
        }
    }

    let cell = SharedCell(Rc::new(RefCell::new(story.instantiate())));
    let slot = CtxSlot(Rc::new(RefCell::new(None)));

    let mut vdom = VirtualDom::new_with_props(
        scenario_harness,
        ScenarioHarnessProps {
            story: story.clone(),
            cell,
            slot: slot.clone(),
        },
    );
    vdom.rebuild(&mut NoOpMutations);

    let Some(ctx) = slot.0.borrow().clone() else {
        outcome.failures.push(format!(
            "scenario '{}': failed to initialize StoryContext inside VirtualDom",
            scenario.name
        ));
        return;
    };

    for (idx, step) in scenario.steps.iter().enumerate() {
        let step_result: Result<(), String> = vdom.in_runtime(|| match step {
            VerifyStep::ApplyPreset(preset_id) => {
                match story.presets().iter().find(|p| p.id == *preset_id) {
                    Some(preset) => ctx.apply_preset(preset).map_err(|e| e.to_string()),
                    None => Err(format!("unknown preset '{preset_id}'")),
                }
            }
            VerifyStep::SelectSubstory(sub_key) => {
                match story
                    .meta()
                    .substories
                    .iter()
                    .find(|m| m.key == sub_key.as_str())
                {
                    Some(meta) => {
                        ctx.select_substory(Some(meta.key));
                        Ok(())
                    }
                    None => Err(format!("unknown substory '{sub_key}'")),
                }
            }
            VerifyStep::SetControl { key, value } => ctx
                .set_control(key, value.clone())
                .map_err(|e| e.to_string()),
            VerifyStep::InvokeAction(action_id) => ctx.invoke_action(action_id),
            VerifyStep::ResetControls => {
                ctx.reset_controls();
                Ok(())
            }
        });

        if let Err(err) = step_result {
            outcome.failures.push(format!(
                "scenario '{}' step #{idx} ({step:?}) failed: {err}",
                scenario.name
            ));
            return;
        }

        vdom.render_immediate(&mut NoOpMutations);
    }

    let html = dioxus_ssr::render(&vdom);
    check_rendered_html(
        story,
        &format!("scenario({})", scenario.name),
        &html,
        audit_gpu,
        outcome,
    );

    ctx.with_instance(|inst| {
        let values = inst.control_values();
        let log = inst.event_log();
        for assertion in &scenario.assertions {
            match assertion {
                VerifyAssertion::ControlEquals { key, expected } => {
                    let actual = values.get(key);
                    if actual != Some(expected) {
                        outcome.failures.push(format!(
                            "scenario '{}': ControlEquals('{key}') expected {expected:?}, got {actual:?}",
                            scenario.name
                        ));
                    }
                }
                VerifyAssertion::EventLogged { name, min_count } => {
                    let count = log.iter().filter(|e| e.name == *name).count();
                    if count < *min_count {
                        outcome.failures.push(format!(
                            "scenario '{}': EventLogged('{name}') expected >= {min_count}, got {count}",
                            scenario.name
                        ));
                    }
                }
                VerifyAssertion::LastStateAfterEquals(expected) => {
                    let actual = log.last().and_then(|e| e.state_after.as_deref());
                    if actual != Some(expected.as_str()) {
                        outcome.failures.push(format!(
                            "scenario '{}': LastStateAfterEquals expected {expected:?}, got {actual:?}",
                            scenario.name
                        ));
                    }
                }
            }
        }
    });
}
