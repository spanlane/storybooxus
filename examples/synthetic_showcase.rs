#![forbid(unsafe_code)]

//! Self-contained synthetic story showcase exercising `storybooxus` + `storycore`
//! without any dependency on `monoxus`, `shadcn-dioxus`, Tailwind CSS, or host-specific UI crates.

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use storybooxus::storycore::{
    CodegenTemplate, ControlColor, ControlValue, EmbedMode, EventKind, PresentationSpec,
    StoryChoice, StoryControls, StoryEntryMeta, StoryPreset, StoryQuery, StoryScenario, Substory,
    ThemeMode, VerifyAssertion, VerifyStep, ViewportPreset,
};
use storybooxus::{
    ErasedStory, StoryCatalog, StoryStage, StorySubstory, StoryWorkbench, TypedStory, VerifyConfig,
    run_story_suite,
};

// ---------------------------------------------------------------------------
// 1. synthetic-button
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
#[story(crate = "::storybooxus::storycore")]
pub enum SyntheticButtonVariant {
    #[default]
    Primary,
    Outline,
    Destructive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Substory)]
#[story(crate = "::storybooxus::storycore")]
pub enum SyntheticButtonSubstory {
    #[substory(title = "Playground", description = "Interactive button playground")]
    Playground,
    #[substory(key = "disabled-state", title = "Disabled State")]
    DisabledState,
    #[substory(key = "sized-variants", title = "Sized Variants")]
    SizedVariants,
}

#[derive(Debug, Clone, PartialEq, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
pub struct SyntheticButtonState {
    #[story(control(label = "Label", library_value = "Button"))]
    pub label: String,
    #[story(control(label = "Variant", library_value = SyntheticButtonVariant::Primary))]
    pub variant: SyntheticButtonVariant,
    #[story(control(label = "Disabled", library_value = false))]
    pub disabled: bool,
    #[story(control(
        label = "Padding X",
        min = 4,
        max = 32,
        step = 4,
        range,
        library_value = 12
    ))]
    pub padding_x: i32,
    #[story(control(label = "Accent"))]
    pub accent: ControlColor,
    /// Unmarked story-owned runtime state preserved across `ResetControls`.
    pub click_count: u32,
}

impl Default for SyntheticButtonState {
    fn default() -> Self {
        Self {
            label: String::from("Button"),
            variant: SyntheticButtonVariant::Primary,
            disabled: false,
            padding_x: 12,
            accent: ControlColor::from_hex("#2563eb").expect("valid hex"),
            click_count: 0,
        }
    }
}

pub fn synthetic_button_story() -> ErasedStory {
    TypedStory::new(
        StoryEntryMeta {
            slug: "synthetic-button",
            title: "Synthetic Button",
            category: "Actions",
            description: "Self-contained button story covering variants, disabled gating, and click telemetry",
            component_name: "SyntheticButton",
            source_file: file!(),
            source_line: line!(),
            substories: SyntheticButtonSubstory::SUBSTORIES,
        },
        SyntheticButtonState::default(),
        |state, ctx| {
            let accent_hex = state.accent.to_compact_hex();
            let (bg, fg, border) = match state.variant {
                SyntheticButtonVariant::Primary => (accent_hex.as_str(), "#ffffff", accent_hex.as_str()),
                SyntheticButtonVariant::Outline => ("#ffffff", accent_hex.as_str(), accent_hex.as_str()),
                SyntheticButtonVariant::Destructive => ("#dc2626", "#ffffff", "#dc2626"),
            };
            let opacity = if state.disabled { "0.5" } else { "1" };
            let tab = if state.disabled { "-1" } else { "0" };
            let btn_style = format!(
                "display: flex; align-items: center; justify-content: center; \
                 padding: 8px {}px; background-color: {bg}; color: {fg}; \
                 border: 1px solid {border}; border-radius: 6px; opacity: {opacity}; \
                 font-family: sans-serif; font-size: 13px; font-weight: 600; cursor: pointer;",
                state.padding_x
            );
            let ctx_click = ctx.clone();

            rsx! {
                StorySubstory {
                    key_id: "playground".to_string(),
                    title: "Playground".to_string(),
                    component_name: Some("SyntheticButton".to_string()),
                    source_file: Some(file!().to_string()),
                    source_line: Some(line!()),
                    div {
                        style: "display: flex; flex-direction: row; align-items: center; gap: 12px;",
                        button {
                            r#type: "button",
                            tabindex: "{tab}",
                            disabled: state.disabled,
                            style: "{btn_style}",
                            onclick: move |_| {
                                ctx_click.update_state(|s, log| {
                                    if s.disabled {
                                        log.record(0, EventKind::Interaction, "click_blocked", None);
                                        return;
                                    }
                                    let before = s.click_count.to_string();
                                    s.click_count += 1;
                                    let after = s.click_count.to_string();
                                    log.record_transition(0, "click", before, after, None);
                                });
                            },
                            "{state.label}"
                        }
                        span {
                            style: "display: block; font-family: monospace; font-size: 12px;",
                            "clicks={state.click_count}"
                        }
                    }
                }
            }
        },
    )
    .with_presets([
        StoryPreset::new("default", "Default").with_substory("playground"),
        StoryPreset::new("destructive-disabled", "Destructive Disabled")
            .with_substory("disabled-state")
            .with_control("variant", ControlValue::Choice(String::from("destructive")))
            .with_control("disabled", ControlValue::Boolean(true))
            .with_control("label", ControlValue::Text(String::from("Delete"))),
        StoryPreset::new("compact-outline", "Compact Outline")
            .with_substory("sized-variants")
            .with_control("variant", ControlValue::Choice(String::from("outline")))
            .with_control("padding_x", ControlValue::Integer(8))
            .with_presentation(
                PresentationSpec::new()
                    .with_theme(ThemeMode::Dark)
                    .with_viewport(ViewportPreset::Mobile),
            ),
    ])
    .with_codegen(CodegenTemplate::rsx_element("SyntheticButton").with_children("\"Button\""))
    .with_action("click", |state, log| {
        if state.disabled {
            log.record_transition(0, "click", "blocked", "blocked", Some(String::from("disabled")));
            return Ok(());
        }
        let before = state.click_count.to_string();
        state.click_count += 1;
        let after = state.click_count.to_string();
        log.record_transition(0, "click", before, after, None);
        Ok(())
    })
    .with_action("reset_clicks", |state, log| {
        let before = state.click_count.to_string();
        state.click_count = 0;
        log.record_transition(0, "reset_clicks", before, "0", None);
        Ok(())
    })
    .with_scenarios([
        StoryScenario::new("disabled-blocks-click")
            .with_step(VerifyStep::ApplyPreset(String::from("destructive-disabled")))
            .with_step(VerifyStep::InvokeAction(String::from("click")))
            .with_assertion(VerifyAssertion::ControlEquals {
                key: String::from("disabled"),
                expected: ControlValue::Boolean(true),
            })
            .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("blocked"))),
        StoryScenario::new("enabled-click-and-reset-preserves-unmarked")
            .with_step(VerifyStep::SetControl {
                key: String::from("padding_x"),
                value: ControlValue::Integer(24),
            })
            .with_step(VerifyStep::InvokeAction(String::from("click")))
            .with_step(VerifyStep::ResetControls)
            .with_assertion(VerifyAssertion::ControlEquals {
                key: String::from("padding_x"),
                expected: ControlValue::Integer(12),
            })
            .with_assertion(VerifyAssertion::EventLogged {
                name: String::from("click"),
                min_count: 1,
            }),
    ])
    .erase()
}

// ---------------------------------------------------------------------------
// 2. synthetic-select
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Substory)]
#[story(crate = "::storybooxus::storycore")]
pub enum SyntheticSelectSubstory {
    #[substory(title = "Closed")]
    Closed,
    #[substory(title = "Searchable")]
    Searchable,
}

#[derive(Debug, Clone, PartialEq, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
pub struct SyntheticSelectState {
    #[story(control(label = "Placeholder", library_value = "Select an option"))]
    pub placeholder: String,
    #[story(control(
        label = "Selected",
        options("apple", "banana", "cherry"),
        library_value = "apple"
    ))]
    pub selected: String,
    #[story(control(label = "Open", library_value = false))]
    pub open: bool,
    #[story(control(label = "Searchable", library_value = false))]
    pub searchable: bool,
    #[story(control(label = "Max Visible", min = 2, max = 10, step = 1, library_value = 5))]
    pub max_visible: i32,
    /// Unmarked runtime highlight index.
    pub highlighted_idx: usize,
}

impl Default for SyntheticSelectState {
    fn default() -> Self {
        Self {
            placeholder: String::from("Select an option"),
            selected: String::from("apple"),
            open: false,
            searchable: false,
            max_visible: 5,
            highlighted_idx: 0,
        }
    }
}

pub fn synthetic_select_story() -> ErasedStory {
    TypedStory::new(
        StoryEntryMeta {
            slug: "synthetic-select",
            title: "Synthetic Select",
            category: "Inputs",
            description: "Self-contained select dropdown story exercising choice controls and open/close transitions",
            component_name: "SyntheticSelect",
            source_file: file!(),
            source_line: line!(),
            substories: SyntheticSelectSubstory::SUBSTORIES,
        },
        SyntheticSelectState::default(),
        |state, _ctx| {
            let status = if state.open { "open" } else { "closed" };
            rsx! {
                div {
                    style: "display: flex; flex-direction: column; gap: 8px; width: 240px;",
                    button {
                        r#type: "button",
                        tabindex: "0",
                        style: "display: flex; justify-content: space-between; padding: 8px 10px; border: 1px solid #cbd5e1; border-radius: 6px; background-color: #ffffff; color: #0f172a; font-family: sans-serif; font-size: 13px;",
                        span {
                            if state.selected.is_empty() { "{state.placeholder}" } else { "{state.selected}" }
                        }
                        span { "{status}" }
                    }
                    if state.open {
                        div {
                            role: "listbox",
                            style: "display: flex; flex-direction: column; gap: 4px; padding: 6px; border: 1px solid #cbd5e1; border-radius: 6px; background-color: #f8fafc;",
                            for opt in ["apple", "banana", "cherry"] {
                                div {
                                    role: "option",
                                    style: "display: block; padding: 4px 8px; border-radius: 4px; font-family: sans-serif; font-size: 12px;",
                                    "{opt}"
                                }
                            }
                        }
                    }
                }
            }
        },
    )
    .with_presets([
        StoryPreset::new("closed", "Closed").with_substory("closed"),
        StoryPreset::new("open-searchable", "Open Searchable")
            .with_substory("searchable")
            .with_control("open", ControlValue::Boolean(true))
            .with_control("searchable", ControlValue::Boolean(true)),
    ])
    .with_codegen(CodegenTemplate::rsx_element("SyntheticSelect"))
    .with_action("toggle_open", |state, log| {
        let before = if state.open { "open" } else { "closed" };
        state.open = !state.open;
        let after = if state.open { "open" } else { "closed" };
        log.record_transition(0, "toggle_open", before, after, None);
        Ok(())
    })
    .with_action("select_banana", |state, log| {
        let before = state.selected.clone();
        state.selected = String::from("banana");
        state.highlighted_idx = 1;
        state.open = false;
        log.record_transition(0, "select_banana", before, "banana", None);
        Ok(())
    })
    .with_scenarios([
        StoryScenario::new("open-transition")
            .with_step(VerifyStep::ApplyPreset(String::from("closed")))
            .with_step(VerifyStep::InvokeAction(String::from("toggle_open")))
            .with_assertion(VerifyAssertion::ControlEquals {
                key: String::from("open"),
                expected: ControlValue::Boolean(true),
            })
            .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("open"))),
        StoryScenario::new("select-banana")
            .with_step(VerifyStep::ApplyPreset(String::from("open-searchable")))
            .with_step(VerifyStep::InvokeAction(String::from("select_banana")))
            .with_assertion(VerifyAssertion::ControlEquals {
                key: String::from("selected"),
                expected: ControlValue::Choice(String::from("banana")),
            })
            .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("banana"))),
    ])
    .erase()
}

// ---------------------------------------------------------------------------
// 3. synthetic-drawer
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
#[story(crate = "::storybooxus::storycore")]
pub enum SyntheticDrawerSide {
    #[default]
    Bottom,
    Right,
    Left,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Substory)]
#[story(crate = "::storybooxus::storycore")]
pub enum SyntheticDrawerSubstory {
    #[substory(key = "bottom-sheet", title = "Bottom Sheet")]
    BottomSheet,
    #[substory(key = "side-sheet", title = "Side Sheet")]
    SideSheet,
}

#[derive(Debug, Clone, PartialEq, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
pub struct SyntheticDrawerState {
    #[story(control(label = "Title", library_value = "Drawer"))]
    pub title: String,
    #[story(control(label = "Side", library_value = SyntheticDrawerSide::Bottom))]
    pub side: SyntheticDrawerSide,
    #[story(control(label = "Dismissible", library_value = true))]
    pub dismissible: bool,
    #[story(control(
        label = "Snap Fraction",
        min = 0.25,
        max = 1.0,
        step = 0.25,
        range,
        library_value = 0.5
    ))]
    pub snap_fraction: f64,
    /// Unmarked runtime open state & dismiss attempt counter.
    pub open: bool,
    pub dismiss_attempts: u32,
}

impl Default for SyntheticDrawerState {
    fn default() -> Self {
        Self {
            title: String::from("Drawer"),
            side: SyntheticDrawerSide::Bottom,
            dismissible: true,
            snap_fraction: 0.5,
            open: false,
            dismiss_attempts: 0,
        }
    }
}

pub fn synthetic_drawer_story() -> ErasedStory {
    TypedStory::new(
        StoryEntryMeta {
            slug: "synthetic-drawer",
            title: "Synthetic Drawer",
            category: "Overlays",
            description: "Self-contained drawer story covering side placement, snap fractions, and dismissible gating",
            component_name: "SyntheticDrawer",
            source_file: file!(),
            source_line: line!(),
            substories: SyntheticDrawerSubstory::SUBSTORIES,
        },
        SyntheticDrawerState::default(),
        |state, _ctx| {
            let status = if state.open { "open" } else { "closed" };
            rsx! {
                div {
                    style: "display: flex; flex-direction: column; gap: 8px; padding: 12px; border: 1px solid #cbd5e1; border-radius: 8px; background-color: #ffffff; color: #0f172a;",
                    span {
                        style: "display: block; font-family: sans-serif; font-size: 14px; font-weight: 600;",
                        "{state.title} ({state.side})"
                    }
                    span {
                        style: "display: block; font-family: monospace; font-size: 12px;",
                        "status={status} snap={state.snap_fraction} dismissible={state.dismissible} attempts={state.dismiss_attempts}"
                    }
                }
            }
        },
    )
    .with_presets([
        StoryPreset::new("bottom-sheet", "Bottom Sheet")
            .with_substory("bottom-sheet")
            .with_control("side", ControlValue::Choice(String::from("bottom")))
            .with_control("dismissible", ControlValue::Boolean(true)),
        StoryPreset::new("locked-right-sheet", "Locked Right Sheet")
            .with_substory("side-sheet")
            .with_control("side", ControlValue::Choice(String::from("right")))
            .with_control("dismissible", ControlValue::Boolean(false))
            .with_control("snap_fraction", ControlValue::Float(0.75)),
    ])
    .with_codegen(CodegenTemplate::rsx_element("SyntheticDrawer"))
    .with_action("open_drawer", |state, log| {
        let before = if state.open { "open" } else { "closed" };
        state.open = true;
        log.record_transition(0, "open_drawer", before, "open", None);
        Ok(())
    })
    .with_action("attempt_dismiss", |state, log| {
        state.dismiss_attempts += 1;
        if state.dismissible {
            state.open = false;
            log.record_transition(0, "attempt_dismiss", "open", "closed", None);
        } else {
            log.record_transition(
                0,
                "attempt_dismiss",
                "open",
                "open",
                Some(String::from("dismissal refused")),
            );
        }
        Ok(())
    })
    .with_scenarios([
        StoryScenario::new("locked-drawer-refuses-dismiss")
            .with_step(VerifyStep::ApplyPreset(String::from("locked-right-sheet")))
            .with_step(VerifyStep::InvokeAction(String::from("open_drawer")))
            .with_step(VerifyStep::InvokeAction(String::from("attempt_dismiss")))
            .with_assertion(VerifyAssertion::ControlEquals {
                key: String::from("dismissible"),
                expected: ControlValue::Boolean(false),
            })
            .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("open"))),
        StoryScenario::new("dismissible-drawer-closes")
            .with_step(VerifyStep::ApplyPreset(String::from("bottom-sheet")))
            .with_step(VerifyStep::InvokeAction(String::from("open_drawer")))
            .with_step(VerifyStep::InvokeAction(String::from("attempt_dismiss")))
            .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("closed"))),
    ])
    .erase()
}

pub fn synthetic_catalog() -> StoryCatalog {
    StoryCatalog::new()
        .with_story(synthetic_button_story())
        .with_story(synthetic_select_story())
        .with_story(synthetic_drawer_story())
}

fn main() {
    let catalog = synthetic_catalog();
    let raw_args: Vec<String> = std::env::args().skip(1).collect();

    if !raw_args.is_empty() {
        let arg_refs: Vec<&str> = raw_args.iter().map(String::as_str).collect();
        let (query, diags) = StoryQuery::from_cli_args(arg_refs);
        for d in &diags {
            eprintln!("query diagnostic: {d}");
        }

        #[derive(Props, Clone, PartialEq)]
        struct CliRenderProps {
            catalog: StoryCatalog,
            query: StoryQuery,
        }

        fn cli_render(props: CliRenderProps) -> Element {
            if props.query.embed == EmbedMode::Preview
                && let Some(slug) = props.query.story.as_deref()
                && let Some(story) = props.catalog.find(slug).cloned()
            {
                return rsx! {
                    StoryStage {
                        story: story,
                        query: Some(props.query),
                        embed: EmbedMode::Preview,
                    }
                };
            }
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    initial_query: Some(props.query),
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(cli_render, CliRenderProps { catalog, query });
        vdom.rebuild(&mut NoOpMutations);
        println!("{}", dioxus_ssr::render(&vdom));
        return;
    }

    let report = run_story_suite(catalog.stories(), &VerifyConfig::default());
    print!("{}", report.to_summary_string());
    if !report.is_ok() {
        std::process::exit(1);
    }
}
