#![forbid(unsafe_code)]

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use storybooxus::storycore::{
    EmbedMode, StoryControls, StoryEntryMeta, audit_rendered_html,
};
use storybooxus::{
    CodePanel, EmbeddedStoryWorkbench, ErasedStory, StoryCatalog, StoryContext, StoryView,
    StoryWorkbench, TypedStory, WorkbenchPalette, story_rsx,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaymentStatus {
    Paid,
    Pending,
}

impl PaymentStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Paid => "Paid",
            Self::Pending => "Pending",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
struct ItemsDemoState {
    #[story(control(label = "Show Spinner", library_value = false))]
    show_spinner: bool,
}

#[test]
fn story_rsx_items_struct_helper_component_and_auto_preserved_if_let_work_end_to_end() {
    let view: StoryView<ItemsDemoState> = story_rsx! {
        state: |state: &ItemsDemoState, _ctx|
        imports: [
            "use demo::PaymentStatus;",
            "use demo::UnusedOnly;",
            "use dioxus::prelude::*;",
        ],
        items: {
            #[derive(Clone, PartialEq)]
            struct Payment {
                id: &'static str,
                status: PaymentStatus,
            }

            fn sample_payments() -> Vec<Payment> {
                vec![
                    Payment { id: "INV-01", status: PaymentStatus::Paid },
                    Payment { id: "INV-02", status: PaymentStatus::Pending },
                ]
            }

            #[component]
            fn StatusChip(label: &'static str) -> Element {
                rsx! {
                    span {
                        class: "chip",
                        "{label}"
                    }
                }
            }
        },
        setup: {
            let show_spinner = state.show_spinner;
        },
        preamble: {
            let payments = sample_payments();
            let last_action: Option<&'static str> = Some("Copied INV-01");
        },
        rsx: {
            div {
                class: "payments-root",
                if show_spinner {
                    span { class: "spinner", "Loading..." }
                }
                if let Some(action) = last_action {
                    p {
                        class: "action-banner",
                        "Action: {action}"
                    }
                } else {
                    p { "No recent action" }
                }
                for (idx, row) in payments.iter().enumerate() {
                    #[story(preserve)]
                    if idx == 0 {
                        div {
                            class: "featured-row",
                            StatusChip { label: row.status.label() }
                            "{row.id}"
                        }
                    }
                }
            }
        }
    };

    // 1. Live SSR executes items (`struct Payment`, `sample_payments`, `#[component] StatusChip`),
    //    `if let`, and preserved `if` at runtime.
    let story = TypedStory::from_view(
        StoryEntryMeta {
            slug: "items-and-if-let",
            title: "Items & If-Let",
            category: "Data",
            description: "Verifies items: and preserved if let codegen",
            component_name: "PaymentTable",
            source_file: file!(),
            source_line: line!(),
            substories: &[],
        },
        ItemsDemoState::default(),
        view.clone(),
    )
    .erase();
    let ctx = StoryContext::headless(story.instantiate());
    #[derive(Clone, PartialEq, Props)]
    struct Harness {
        ctx: StoryContext,
    }
    let mut vdom = VirtualDom::new_with_props(|p: Harness| p.ctx.render(), Harness { ctx });
    vdom.rebuild(&mut NoOpMutations);
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Action: Copied INV-01"), "{html}");
    assert!(html.contains("Paid"), "{html}");
    assert!(html.contains("INV-01"), "{html}");
    assert!(!html.contains("Loading..."), "{html}");

    // 2. Headless codegen retains PaymentStatus (referenced ONLY inside items:), drops UnusedOnly,
    //    emits items before preamble before rsx!, evaluates `if show_spinner` at render time,
    //    and auto-preserves `if let Some(action) = last_action` + `#[story(preserve)] if idx == 0`.
    let headless_off = view.render_codegen(&ItemsDemoState { show_spinner: false }, false);
    assert!(
        headless_off.contains("use demo::PaymentStatus;\n"),
        "import referenced solely inside items: must be retained:\n{headless_off}"
    );
    assert!(!headless_off.contains("UnusedOnly"), "{headless_off}");
    assert!(headless_off.contains("struct Payment"), "{headless_off}");
    assert!(headless_off.contains("fn sample_payments()"), "{headless_off}");
    assert!(headless_off.contains("fn StatusChip("), "{headless_off}");
    assert!(
        headless_off.contains("if let Some(action) = last_action {"),
        "{headless_off}"
    );
    assert!(headless_off.contains("\"Action: {action}\""), "{headless_off}");
    assert!(headless_off.contains("} else {"), "{headless_off}");
    assert!(headless_off.contains("if idx == 0 {"), "{headless_off}");
    assert!(!headless_off.contains("Loading..."), "{headless_off}");
    assert!(!headless_off.contains("payments-root"), "{headless_off}");
    assert!(!headless_off.contains("action-banner"), "{headless_off}");

    // `if show_spinner` still evaluates at codegen time when toggled to true.
    let headless_on = view.render_codegen(&ItemsDemoState { show_spinner: true }, false);
    assert!(headless_on.contains("\"Loading...\""), "{headless_on}");
    assert!(!headless_on.contains("if show_spinner"), "{headless_on}");

    // Styled codegen preserves class attributes alongside items and preserved `if let`.
    let styled = view.render_styled_codegen(&ItemsDemoState { show_spinner: false }, false);
    assert!(styled.contains("class: \"payments-root\","), "{styled}");
    assert!(styled.contains("class: \"action-banner\","), "{styled}");
    assert!(styled.contains("class: \"featured-row\","), "{styled}");
    assert!(styled.contains("struct Payment"), "{styled}");
    assert!(styled.contains("if let Some(action) = last_action {"), "{styled}");
}

#[test]
fn code_panel_styled_default_toggle_gate_and_syntax_highlighting_pass_gpu_audit() {
    let view: StoryView<ItemsDemoState> = story_rsx! {
        state: |_state: &ItemsDemoState, _ctx|
        imports: [
            "use demo::Card;",
        ],
        rsx: {
            div {
                class: "styled-card-shell",
                "Hello"
            }
        }
    };
    let story: ErasedStory = TypedStory::from_view(
        StoryEntryMeta {
            slug: "code-panel-highlight",
            title: "Highlight",
            category: "Code",
            description: "CodePanel styled default and syntax highlight test",
            component_name: "Card",
            source_file: file!(),
            source_line: line!(),
            substories: &[],
        },
        ItemsDemoState::default(),
        view,
    )
    .erase();

    #[derive(Clone, PartialEq, Props)]
    struct CodePanelHarnessProps {
        story: ErasedStory,
        context: StoryContext,
        code_default_styled: bool,
        show_styled_toggle: bool,
        palette: WorkbenchPalette,
    }

    fn render_panel(
        story: &ErasedStory,
        code_default_styled: bool,
        show_styled_toggle: bool,
        palette: WorkbenchPalette,
    ) -> String {
        let ctx = StoryContext::headless(story.instantiate());
        let mut vdom = VirtualDom::new_with_props(
            |p: CodePanelHarnessProps| {
                rsx! {
                    CodePanel {
                        story: p.story,
                        context: p.context,
                        embed: EmbedMode::Preview,
                        palette: p.palette,
                        code_default_styled: p.code_default_styled,
                        show_styled_toggle: p.show_styled_toggle,
                    }
                }
            },
            CodePanelHarnessProps {
                story: story.clone(),
                context: ctx,
                code_default_styled,
                show_styled_toggle,
                palette,
            },
        );
        vdom.rebuild(&mut NoOpMutations);
        dioxus_ssr::render(&vdom)
    }

    // 1. Default props `(false, true)`: headless RSX initially, toggle visible, syntax-highlighted.
    let default_html = render_panel(&story, false, true, WorkbenchPalette::light());
    if let Err(errs) = audit_rendered_html(&default_html) {
        panic!("Default CodePanel failed style_audit:\n{errs:#?}\nHTML:\n{default_html}");
    }
    assert!(default_html.contains("data-code-styled-toggle=\"true\""));
    assert!(default_html.contains("aria-checked=\"false\""));
    assert!(!default_html.contains("styled-card-shell"), "{default_html}");
    assert!(default_html.contains("data-code-highlighted=\"true\""));
    assert!(default_html.contains("data-hl-token=\"hl-mac\""), "{default_html}");
    assert!(default_html.contains("data-hl-token=\"hl-str\""), "{default_html}");
    assert!(default_html.contains("color: #56b6c2;"), "{default_html}");
    assert!(default_html.contains("color: #98c379;"), "{default_html}");
    assert!(!default_html.contains("<style"), "{default_html}");

    // 2. Styled-only mode `(true, false)`: renders styled RSX initially, omits toggle control.
    let styled_only_html = render_panel(&story, true, false, WorkbenchPalette::dark());
    if let Err(errs) = audit_rendered_html(&styled_only_html) {
        panic!("Styled-only CodePanel failed style_audit:\n{errs:#?}\nHTML:\n{styled_only_html}");
    }
    assert!(
        !styled_only_html.contains("data-code-styled-toggle"),
        "{styled_only_html}"
    );
    assert!(
        styled_only_html.contains("styled-card-shell"),
        "{styled_only_html}"
    );
    assert!(styled_only_html.contains("data-code-highlighted=\"true\""));
    assert!(styled_only_html.contains("data-hl-token=\"hl-str\""), "{styled_only_html}");

    // 3. StoryWorkbench & EmbeddedStoryWorkbench forward both props cleanly (including Compact mode).
    #[derive(Clone, PartialEq, Props)]
    struct WorkbenchForwardProps {
        story: ErasedStory,
        embedded: bool,
    }
    for embedded in [false, true] {
        let mut vdom = VirtualDom::new_with_props(
            |p: WorkbenchForwardProps| {
                if p.embedded {
                    rsx! {
                        EmbeddedStoryWorkbench {
                            story: p.story,
                            embed: Some(EmbedMode::Full),
                            code_default_styled: true,
                            show_styled_toggle: false,
                        }
                    }
                } else {
                    rsx! {
                        StoryWorkbench {
                            catalog: StoryCatalog::new().with_story(p.story),
                            embed: Some(EmbedMode::Full),
                            code_default_styled: true,
                            show_styled_toggle: false,
                        }
                    }
                }
            },
            WorkbenchForwardProps {
                story: story.clone(),
                embedded,
            },
        );
        vdom.rebuild(&mut NoOpMutations);
        let wb_html = dioxus_ssr::render(&vdom);
        if let Err(errs) = audit_rendered_html(&wb_html) {
            panic!("Workbench (embedded={embedded}) failed style_audit:\n{errs:#?}");
        }
        assert!(wb_html.contains("styled-card-shell"), "embedded={embedded}: {wb_html}");
        assert!(
            !wb_html.contains("data-code-styled-toggle"),
            "embedded={embedded}: {wb_html}"
        );
        assert!(wb_html.contains("data-code-highlighted=\"true\""));
    }
}
