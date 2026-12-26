//! Zag.js-style chronological event and state-transition log panel.

use dioxus::prelude::*;
use storycore::EventKind;

use crate::components::is_button_activation_key;
use crate::components::styles::{
    WorkbenchPalette, badge_style, muted_text_style, panel_body_style, pill_button_style,
};
use crate::context::StoryContext;

fn event_kind_label(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Interaction => "interaction",
        EventKind::StateTransition => "transition",
        EventKind::ControlChange => "control",
        EventKind::PresetApplied => "preset",
        EventKind::SubstorySelected => "substory",
        EventKind::ActionInvoked => "action",
        EventKind::Reset => "reset",
        EventKind::Custom => "custom",
    }
}

/// Renders chronological story events (`#seq`, `kind`, `name`, `detail`, `before -> after`)
/// with a Clear button.
#[component]
pub fn EventLogPanel(context: StoryContext, palette: WorkbenchPalette) -> Element {
    let _rev = context.revision();

    let entries = context.with_instance(|inst| inst.event_log().iter().cloned().collect::<Vec<_>>());
    let live_state = context.inspect_state();
    let body_style = panel_body_style();
    let clear_style = pill_button_style(palette, false);
    let badge_s = badge_style(palette);
    let muted_s = muted_text_style(palette);
    let row_style = format!(
        "display: flex; flex-direction: row; flex-wrap: wrap; align-items: center; gap: 6px; \
         padding: 6px 8px; border: 1px solid {}; border-radius: 6px; background-color: {}; \
         font-family: monospace; font-size: 11px; box-sizing: border-box;",
        palette.border, palette.bg
    );

    let ctx_clear = context.clone();
    let trigger_clear = move || {
        ctx_clear.clear_events();
    };

    rsx! {
        div {
            style: "{body_style}",
            if !live_state.is_empty() {
                div {
                    style: "display: flex; flex-direction: column; gap: 6px;",
                    "data-state-inspector": "true",
                    span {
                        style: "{muted_s}",
                        "Live State"
                    }
                    for (state_key, state_value) in live_state {
                        div {
                            style: "{row_style}",
                            "data-state-key": "{state_key}",
                            span {
                                style: "{muted_s} font-family: monospace;",
                                "{state_key}"
                            }
                            span {
                                style: "display: block; font-family: monospace; font-weight: 600;",
                                "{state_value}"
                            }
                        }
                    }
                }
            }
            div {
                style: "display: flex; flex-direction: row; align-items: center; justify-content: space-between; gap: 8px;",
                span {
                    style: "{muted_s}",
                    "Interaction & state log"
                }
                button {
                    r#type: "button",
                    tabindex: "0",
                    aria_label: "Clear event log",
                    style: "{clear_style} height: 24px; padding: 0 8px; font-size: 11px;",
                    onclick: {
                        let trigger = trigger_clear.clone();
                        move |_| trigger()
                    },
                    onkeydown: {
                        let trigger = trigger_clear;
                        move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                trigger();
                            }
                        }
                    },
                    "Clear"
                }
            }

            if entries.is_empty() {
                p {
                    style: "margin: 0; padding: 16px 0; text-align: center; {muted_s}",
                    "Interact with the component on stage to record events."
                }
            } else {
                div {
                    style: "display: flex; flex-direction: column; gap: 6px;",
                    for entry in entries {
                        div {
                            style: "{row_style}",
                            span {
                                style: "{muted_s} font-family: monospace;",
                                "#{entry.seq}"
                            }
                            span {
                                style: "{badge_s}",
                                "{event_kind_label(entry.kind)}"
                            }
                            span {
                                style: "display: block; font-family: monospace; font-weight: 600;",
                                "{entry.name}"
                            }
                            if let (Some(before), Some(after)) = (&entry.state_before, &entry.state_after) {
                                span {
                                    style: "display: block; font-family: monospace;",
                                    "{before} -> {after}"
                                }
                            }
                            if let Some(detail) = &entry.detail {
                                span {
                                    style: "{muted_s} font-family: monospace;",
                                    "{detail}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
