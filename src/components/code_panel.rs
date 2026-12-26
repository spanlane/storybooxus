//! RSX codegen panel (copy) with debug-only URL/CLI/fixture inspector.

use dioxus::prelude::*;
use storycore::EmbedMode;
use syntax_highlight::{BuiltinHighlighter, CodeHighlighter, Language, token_rgba};

use crate::components::icons::{CheckIcon, CopyIcon};
use crate::components::is_button_activation_key;
use crate::components::styles::{
    WorkbenchPalette, code_block_style, icon_button_style, muted_text_style, panel_body_style,
    pill_button_style, toggle_thumb_style, toggle_track_style,
};
use crate::context::StoryContext;
use crate::story::ErasedStory;

fn copy_to_clipboard(_text: &str) {
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    crate::query_web::copy_text_to_clipboard(_text);
}

enum HighlightedSegment {
    Plain(String),
    Token {
        cls: &'static str,
        style: String,
        text: String,
    },
}

fn hex_color_is_dark(hex: &str) -> bool {
    let trimmed = hex.trim().strip_prefix('#').unwrap_or("");
    if trimmed.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        )
    {
        let luma = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
        return luma < 128;
    }
    true
}

fn rgba_hex(rgba: [u8; 4]) -> String {
    let [r, g, b, _] = rgba;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn push_plain(segments: &mut Vec<HighlightedSegment>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(HighlightedSegment::Plain(prev)) = segments.last_mut() {
        prev.push_str(text);
    } else {
        segments.push(HighlightedSegment::Plain(String::from(text)));
    }
}

fn highlight_rsx_segments(code: &str, dark_surface: bool) -> Vec<HighlightedSegment> {
    let lines = BuiltinHighlighter.highlight_code(Language::Rust, code);
    let mut segments = Vec::new();
    for (line_idx, spans) in lines.into_iter().enumerate() {
        if line_idx > 0 {
            push_plain(&mut segments, "\n");
        }
        for span in spans {
            if span.text.is_empty() {
                continue;
            }
            if let Some(cls) = span.kind.css_class() {
                let hex = rgba_hex(token_rgba(span.kind, dark_surface));
                segments.push(HighlightedSegment::Token {
                    cls,
                    style: format!("color: {hex};"),
                    text: String::from(span.text),
                });
            } else {
                push_plain(&mut segments, span.text);
            }
        }
    }
    segments
}

/// Displays minimal generated RSX code (eliding props equal to `library_value`) and a Copy
/// button. When `show_debug` is set it additionally renders the synchronized URL query,
/// CLI arguments, and the registered fixture list (click to apply).
#[component]
pub fn CodePanel(
    story: ErasedStory,
    context: StoryContext,
    embed: EmbedMode,
    palette: WorkbenchPalette,
    #[props(default)] show_debug: bool,
    #[props(default)] code_default_styled: bool,
    #[props(default = true)] show_styled_toggle: bool,
    #[props(default)] on_copy: Option<EventHandler<String>>,
    #[props(default)] on_change: Option<EventHandler<()>>,
) -> Element {
    let _rev = context.revision();
    let mut copied = use_signal(|| false);
    let mut styled = use_signal(|| code_default_styled);

    let fallback_template = story.effective_codegen();
    let rsx_code = if styled() {
        context.render_styled_codegen(Some(&fallback_template), false)
    } else {
        context.render_codegen(Some(&fallback_template), false)
    };

    let body_style = panel_body_style();
    let code_style = code_block_style(palette);
    let muted_s = muted_text_style(palette);
    let is_copied = copied();
    let is_styled = styled();
    let styled_track_s = toggle_track_style(palette, is_styled);
    let styled_thumb_s = toggle_thumb_style(palette, is_styled);
    let copy_btn_s = icon_button_style(palette, is_copied);

    let mut toggle_styled = move || {
        styled.set(!styled());
        copied.set(false);
    };
    let mut toggle_styled_key = toggle_styled;

    let code_for_copy = rsx_code.clone();
    let code_is_dark = hex_color_is_dark(palette.code_bg);
    let highlighted_segments = highlight_rsx_segments(&rsx_code, code_is_dark);
    let mut do_copy = move || {
        copy_to_clipboard(&code_for_copy);
        if let Some(cb) = on_copy {
            cb.call(code_for_copy.clone());
        }
        copied.set(true);
    };
    let mut do_copy_key = do_copy.clone();

    let debug_section = if show_debug {
        let query = context.to_query_with_options(story.slug(), embed, true, true);
        let url_query = query.to_query_str();
        let cli_args = query.to_cli_args().join(" ");
        let fixtures: Vec<(String, String)> = story
            .fixtures()
            .iter()
            .map(|f| (f.id.clone(), f.label.clone()))
            .collect();
        let fixture_btn_s = pill_button_style(palette, false);
        let ctx_fx = context.clone();
        let story_fx = story.clone();
        rsx! {
            div {
                style: "display: flex; flex-direction: column; gap: 4px;",
                "data-code-debug": "true",
                span {
                    style: "{muted_s}",
                    "URL Query"
                }
                pre {
                    style: "{code_style}",
                    code {
                        style: "font-family: monospace;",
                        if url_query.is_empty() { "?" } else { "{url_query}" }
                    }
                }
            }
            div {
                style: "display: flex; flex-direction: column; gap: 4px;",
                span {
                    style: "{muted_s}",
                    "CLI Flags"
                }
                pre {
                    style: "{code_style}",
                    code {
                        style: "font-family: monospace;",
                        "{cli_args}"
                    }
                }
            }
            div {
                style: "display: flex; flex-direction: column; gap: 4px;",
                span {
                    style: "{muted_s}",
                    "Fixtures"
                }
                if fixtures.is_empty() {
                    span {
                        style: "{muted_s}",
                        "No fixtures registered."
                    }
                } else {
                    div {
                        style: "display: flex; flex-direction: row; flex-wrap: wrap; gap: 4px;",
                        for (fid, flabel) in fixtures {
                            {
                                let ctx_apply = ctx_fx.clone();
                                let story_apply = story_fx.clone();
                                let fid_apply = fid.clone();
                                let apply = move || {
                                    if let Some(fixture) = story_apply
                                        .fixtures()
                                        .iter()
                                        .find(|f| f.id == fid_apply)
                                    {
                                        let _ = ctx_apply.apply_fixture(fixture);
                                        if let Some(cb) = on_change {
                                            cb.call(());
                                        }
                                    }
                                };
                                let apply_key = apply.clone();
                                rsx! {
                                    button {
                                        r#type: "button",
                                        tabindex: "0",
                                        "data-fixture-id": "{fid}",
                                        style: "{fixture_btn_s}",
                                        onclick: move |_| apply(),
                                        onkeydown: move |evt: KeyboardEvent| {
                                            if is_button_activation_key(&evt) {
                                                evt.prevent_default();
                                                apply_key();
                                            }
                                        },
                                        "{flabel}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        VNode::empty()
    };

    rsx! {
        div {
            style: "{body_style}",
            div {
                style: "display: flex; flex-direction: row; align-items: center; justify-content: space-between; gap: 8px;",
                span {
                    style: "{muted_s}",
                    "RSX"
                }
                div {
                    style: "display: flex; flex-direction: row; align-items: center; gap: 10px;",
                    if show_styled_toggle {
                        div {
                            style: "display: flex; flex-direction: row; align-items: center; gap: 6px;",
                            span {
                                style: "{muted_s}",
                                "Styled"
                            }
                            button {
                                r#type: "button",
                                role: "switch",
                                aria_checked: if is_styled { "true" } else { "false" },
                                aria_label: "Styled",
                                tabindex: "0",
                                "data-code-styled-toggle": "true",
                                style: "{styled_track_s}",
                                onclick: move |_| toggle_styled(),
                                onkeydown: move |evt: KeyboardEvent| {
                                    if is_button_activation_key(&evt) {
                                        evt.prevent_default();
                                        toggle_styled_key();
                                    }
                                },
                                span {
                                    style: "{styled_thumb_s}",
                                }
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        tabindex: "0",
                        aria_label: "Copy code",
                        "data-code-copy": "true",
                        style: "{copy_btn_s}",
                        onclick: move |_| do_copy(),
                        onmouseleave: move |_| copied.set(false),
                        onkeydown: move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                do_copy_key();
                            }
                        },
                        if is_copied {
                            CheckIcon { stroke: palette.text }
                        } else {
                            CopyIcon { stroke: palette.text }
                        }
                    }
                }
            }

            pre {
                style: "{code_style}",
                code {
                    style: "font-family: monospace;",
                    "data-code-highlighted": "true",
                    for (idx, seg) in highlighted_segments.into_iter().enumerate() {
                        match seg {
                            HighlightedSegment::Plain(text) => rsx! { "{text}" },
                            HighlightedSegment::Token { cls, style, text } => rsx! {
                                span {
                                    key: "{idx}",
                                    "data-hl-token": "{cls}",
                                    style: "{style}",
                                    "{text}"
                                }
                            },
                        }
                    }
                }
            }

            {debug_section}
        }
    }
}
