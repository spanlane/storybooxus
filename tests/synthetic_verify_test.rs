#![forbid(unsafe_code)]

#[cfg(feature = "verify")]
mod verify_suite_tests {
    use dioxus::core::NoOpMutations;
    use dioxus::prelude::*;
    use storybooxus::storycore::{
        CodegenTemplate, ControlColor, ControlValue, EmbedMode, PresentationSpec, StoryChoice,
        StoryControls, StoryEntryMeta, StoryPreset, StoryQuery, StoryScenario, Substory, ThemeMode,
        VerifyAssertion, VerifyStep, ViewportPreset, audit_rendered_html, generate_rsx,
    };
    use storybooxus::{
        ErasedStory, StoryCatalog, StoryContext, StorySubstory, StoryWorkbench, TypedStory,
        VerifyConfig, run_story_suite,
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
    #[story(crate = "::storybooxus::storycore")]
    enum ButtonVariant {
        #[default]
        Primary,
        Outline,
        Destructive,
    }

    #[allow(dead_code)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Substory)]
    #[story(crate = "::storybooxus::storycore")]
    enum ButtonSubstory {
        Playground,
        #[substory(key = "disabled-state")]
        DisabledState,
        #[substory(key = "sized-variants")]
        SizedVariants,
    }

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storybooxus::storycore")]
    struct ButtonState {
        #[story(control(label = "Label", library_value = "Button"))]
        label: String,
        #[story(control(label = "Variant", library_value = ButtonVariant::Primary))]
        variant: ButtonVariant,
        #[story(control(label = "Disabled", library_value = false))]
        disabled: bool,
        #[story(control(label = "Padding X", min = 4, max = 32, step = 4, range, library_value = 12))]
        padding_x: i32,
        #[story(control(label = "Accent"))]
        accent: ControlColor,
        click_count: u32,
    }

    impl Default for ButtonState {
        fn default() -> Self {
            Self {
                label: String::from("Button"),
                variant: ButtonVariant::Primary,
                disabled: false,
                padding_x: 12,
                accent: ControlColor::from_hex("#2563eb").unwrap(),
                click_count: 0,
            }
        }
    }

    #[allow(dead_code)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Substory)]
    #[story(crate = "::storybooxus::storycore")]
    enum SelectSubstory {
        Closed,
        Searchable,
    }

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storybooxus::storycore")]
    struct SelectState {
        #[story(control(label = "Placeholder", library_value = "Select an option"))]
        placeholder: String,
        #[story(control(
            label = "Selected",
            options("apple", "banana", "cherry"),
            library_value = "apple"
        ))]
        selected: String,
        #[story(control(label = "Open", library_value = false))]
        open: bool,
        #[story(control(label = "Searchable", library_value = false))]
        searchable: bool,
        #[story(control(label = "Max Visible", min = 2, max = 10, step = 1, library_value = 5))]
        max_visible: i32,
        highlighted_idx: usize,
    }

    impl Default for SelectState {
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

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
    #[story(crate = "::storybooxus::storycore")]
    enum DrawerSide {
        #[default]
        Bottom,
        Right,
        Left,
        Top,
    }

    #[allow(dead_code)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Substory)]
    #[story(crate = "::storybooxus::storycore")]
    enum DrawerSubstory {
        #[substory(key = "bottom-sheet")]
        BottomSheet,
        #[substory(key = "side-sheet")]
        SideSheet,
    }

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storybooxus::storycore")]
    struct DrawerState {
        #[story(control(label = "Title", library_value = "Drawer"))]
        title: String,
        #[story(control(label = "Side", library_value = DrawerSide::Bottom))]
        side: DrawerSide,
        #[story(control(label = "Dismissible", library_value = true))]
        dismissible: bool,
        #[story(control(
            label = "Snap Fraction",
            min = 0.25,
            max = 1.0,
            step = 0.25,
            range,
            library_value = 0.5
        ))]
        snap_fraction: f64,
        open: bool,
        dismiss_attempts: u32,
    }

    impl Default for DrawerState {
        fn default() -> Self {
            Self {
                title: String::from("Drawer"),
                side: DrawerSide::Bottom,
                dismissible: true,
                snap_fraction: 0.5,
                open: false,
                dismiss_attempts: 0,
            }
        }
    }

    fn build_catalog() -> StoryCatalog {
        let button: ErasedStory = TypedStory::new(
            StoryEntryMeta {
                slug: "synthetic-button",
                title: "Synthetic Button",
                category: "Actions",
                description: "Synthetic button",
                component_name: "SyntheticButton",
                source_file: file!(),
                source_line: line!(),
                substories: ButtonSubstory::SUBSTORIES,
            },
            ButtonState::default(),
            |state, _ctx| {
                let hex = state.accent.to_compact_hex();
                rsx! {
                    StorySubstory {
                        key_id: "playground".to_string(),
                        title: "Playground".to_string(),
                        component_name: Some("SyntheticButton".to_string()),
                        source_file: Some(file!().to_string()),
                        source_line: Some(line!()),
                        button {
                            r#type: "button",
                            tabindex: if state.disabled { "-1" } else { "0" },
                            style: "display: flex; padding: 8px {state.padding_x}px; background-color: {hex}; color: #ffffff; border-radius: 6px;",
                            "{state.label} ({state.click_count})"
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
                .with_control("disabled", ControlValue::Boolean(true)),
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
        .with_codegen(CodegenTemplate::rsx_element("SyntheticButton"))
        .with_action("click", |s, log| {
            if s.disabled {
                log.record_transition(0, "click", "blocked", "blocked", None);
            } else {
                let b = s.click_count.to_string();
                s.click_count += 1;
                let a = s.click_count.to_string();
                log.record_transition(0, "click", b, a, None);
            }
            Ok(())
        })
        .with_scenarios([
            StoryScenario::new("disabled-click-blocked")
                .with_step(VerifyStep::ApplyPreset(String::from("destructive-disabled")))
                .with_step(VerifyStep::InvokeAction(String::from("click")))
                .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("blocked"))),
            StoryScenario::new("enabled-click-and-reset")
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
        .erase();

        let select: ErasedStory = TypedStory::new(
            StoryEntryMeta {
                slug: "synthetic-select",
                title: "Synthetic Select",
                category: "Inputs",
                description: "Synthetic select",
                component_name: "SyntheticSelect",
                source_file: file!(),
                source_line: line!(),
                substories: SelectSubstory::SUBSTORIES,
            },
            SelectState::default(),
            |state, _ctx| {
                rsx! {
                    div {
                        style: "display: flex; flex-direction: column; gap: 4px;",
                        span { "{state.selected}" }
                        span { "{state.highlighted_idx}" }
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
        .with_action("toggle_open", |s, log| {
            let b = if s.open { "open" } else { "closed" };
            s.open = !s.open;
            let a = if s.open { "open" } else { "closed" };
            log.record_transition(0, "toggle_open", b, a, None);
            Ok(())
        })
        .with_action("select_banana", |s, log| {
            let b = s.selected.clone();
            s.selected = String::from("banana");
            s.highlighted_idx = 1;
            log.record_transition(0, "select_banana", b, "banana", None);
            Ok(())
        })
        .with_scenarios([
            StoryScenario::new("open-transition")
                .with_step(VerifyStep::ApplyPreset(String::from("closed")))
                .with_step(VerifyStep::InvokeAction(String::from("toggle_open")))
                .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("open"))),
            StoryScenario::new("select-banana")
                .with_step(VerifyStep::InvokeAction(String::from("select_banana")))
                .with_assertion(VerifyAssertion::ControlEquals {
                    key: String::from("selected"),
                    expected: ControlValue::Choice(String::from("banana")),
                }),
        ])
        .erase();

        let drawer: ErasedStory = TypedStory::new(
            StoryEntryMeta {
                slug: "synthetic-drawer",
                title: "Synthetic Drawer",
                category: "Overlays",
                description: "Synthetic drawer",
                component_name: "SyntheticDrawer",
                source_file: file!(),
                source_line: line!(),
                substories: DrawerSubstory::SUBSTORIES,
            },
            DrawerState::default(),
            |state, _ctx| {
                rsx! {
                    div {
                        style: "display: flex; flex-direction: column; gap: 4px;",
                        span { "{state.title}" }
                        span { "{state.dismiss_attempts}" }
                    }
                }
            },
        )
        .with_presets([
            StoryPreset::new("bottom-sheet", "Bottom Sheet")
                .with_substory("bottom-sheet")
                .with_control("dismissible", ControlValue::Boolean(true)),
            StoryPreset::new("locked-right-sheet", "Locked Right Sheet")
                .with_substory("side-sheet")
                .with_control("side", ControlValue::Choice(String::from("right")))
                .with_control("dismissible", ControlValue::Boolean(false)),
        ])
        .with_codegen(CodegenTemplate::rsx_element("SyntheticDrawer"))
        .with_action("open_drawer", |s, log| {
            s.open = true;
            log.record_transition(0, "open_drawer", "closed", "open", None);
            Ok(())
        })
        .with_action("attempt_dismiss", |s, log| {
            s.dismiss_attempts += 1;
            if s.dismissible {
                s.open = false;
                log.record_transition(0, "attempt_dismiss", "open", "closed", None);
            } else {
                log.record_transition(0, "attempt_dismiss", "open", "open", None);
            }
            Ok(())
        })
        .with_scenarios([
            StoryScenario::new("locked-drawer-refuses-dismiss")
                .with_step(VerifyStep::ApplyPreset(String::from("locked-right-sheet")))
                .with_step(VerifyStep::InvokeAction(String::from("open_drawer")))
                .with_step(VerifyStep::InvokeAction(String::from("attempt_dismiss")))
                .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("open"))),
            StoryScenario::new("dismissible-drawer-closes")
                .with_step(VerifyStep::ApplyPreset(String::from("bottom-sheet")))
                .with_step(VerifyStep::InvokeAction(String::from("open_drawer")))
                .with_step(VerifyStep::InvokeAction(String::from("attempt_dismiss")))
                .with_assertion(VerifyAssertion::LastStateAfterEquals(String::from("closed"))),
        ])
        .erase();

        StoryCatalog::new()
            .with_story(button)
            .with_story(select)
            .with_story(drawer)
    }

    #[test]
    fn synthetic_suite_passes_all_presets_substories_scenarios_and_audits() {
        let catalog = build_catalog();
        let report = run_story_suite(catalog.stories(), &VerifyConfig::default());

        assert!(
            report.is_ok(),
            "synthetic suite failed:\n{}",
            report.to_summary_string()
        );
        assert_eq!(report.outcomes.len(), 3);

        // synthetic-button: 3 presets, 3 substories, 2 scenarios
        assert_eq!(report.outcomes[0].story_slug, "synthetic-button");
        assert_eq!(report.outcomes[0].presets_checked, 3);
        assert_eq!(report.outcomes[0].substories_checked, 3);
        assert_eq!(report.outcomes[0].scenarios_checked, 2);

        // synthetic-select: 2 presets, 2 substories, 2 scenarios
        assert_eq!(report.outcomes[1].story_slug, "synthetic-select");
        assert_eq!(report.outcomes[1].presets_checked, 2);
        assert_eq!(report.outcomes[1].substories_checked, 2);
        assert_eq!(report.outcomes[1].scenarios_checked, 2);

        // synthetic-drawer: 2 presets, 2 substories, 2 scenarios
        assert_eq!(report.outcomes[2].story_slug, "synthetic-drawer");
        assert_eq!(report.outcomes[2].presets_checked, 2);
        assert_eq!(report.outcomes[2].substories_checked, 2);
        assert_eq!(report.outcomes[2].scenarios_checked, 2);
    }

    #[test]
    fn cli_and_url_query_apply_knobs_and_preview_embed_omits_workbench_chrome() {
        let catalog = build_catalog();

        let (cli_query, cli_diags) = StoryQuery::from_cli_args([
            "--story",
            "synthetic-button",
            "--preset",
            "compact-outline",
            "--knob",
            "padding_x=20",
            "--embed",
            "preview",
        ]);
        assert!(cli_diags.is_empty(), "cli_diags: {cli_diags:?}");

        let qs = cli_query.to_query_str();
        let (url_query, url_diags) = StoryQuery::from_query_str(&qs);
        assert!(url_diags.is_empty(), "url_diags: {url_diags:?}");
        assert_eq!(url_query, cli_query);

        let button = catalog.find("synthetic-button").expect("button story");
        let ctx = StoryContext::headless(button.instantiate());
        let apply_diags = ctx.apply_query(button, &url_query, EmbedMode::Preview);
        assert!(apply_diags.is_empty(), "apply_diags: {apply_diags:?}");

        ctx.with_instance(|inst| {
            let vals = inst.control_values();
            assert_eq!(vals.get("padding_x"), Some(&ControlValue::Integer(20)));
            let code = generate_rsx(
                button.codegen().unwrap(),
                inst.control_specs(),
                &vals,
                false,
            );
            assert!(code.contains("padding_x: 20"));
            assert!(!code.contains("disabled: false"));
        });

        #[derive(Props, Clone, PartialEq)]
        struct RenderProps {
            catalog: StoryCatalog,
            query: StoryQuery,
            embed: EmbedMode,
        }

        fn render_harness(props: RenderProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    initial_query: Some(props.query),
                    embed: Some(props.embed),
                }
            }
        }

        // Full workbench SSR
        let mut full_vdom = VirtualDom::new_with_props(
            render_harness,
            RenderProps {
                catalog: catalog.clone(),
                query: url_query.clone(),
                embed: EmbedMode::Full,
            },
        );
        full_vdom.rebuild(&mut NoOpMutations);
        let full_html = dioxus_ssr::render(&full_vdom);
        assert!(
            audit_rendered_html(&full_html).is_ok(),
            "Full workbench failed style_audit"
        );
        assert!(full_html.contains("data-story-workbench=\"true\""));
        assert!(full_html.contains("data-story-slug=\"synthetic-button\""));
        assert!(full_html.contains("data-lens-component=\"SyntheticButton\""));
        assert!(full_html.contains("data-lens-source="));

        // Preview embed SSR omits workbench chrome while preserving provenance
        let mut preview_vdom = VirtualDom::new_with_props(
            render_harness,
            RenderProps {
                catalog,
                query: url_query,
                embed: EmbedMode::Preview,
            },
        );
        preview_vdom.rebuild(&mut NoOpMutations);
        let preview_html = dioxus_ssr::render(&preview_vdom);
        assert!(
            audit_rendered_html(&preview_html).is_ok(),
            "Preview embed failed style_audit"
        );
        assert!(!preview_html.contains("data-story-workbench=\"true\""));
        assert!(preview_html.contains("data-story-stage=\"true\""));
        assert!(preview_html.contains("data-story-ready=\"true\""));
        assert!(preview_html.contains("data-story-slug=\"synthetic-button\""));
        assert!(preview_html.contains("data-story-embed=\"preview\""));
        assert!(preview_html.contains("data-lens-component=\"SyntheticButton\""));
        assert!(preview_html.contains("data-lens-source="));
    }

    #[test]
    fn preview_embed_custom_viewport_is_borderless_fixed_size_and_defer_web_query_frame0_is_deterministic() {
        let catalog = build_catalog();
        let button = catalog.find("synthetic-button").expect("button story").clone();

        // 1. Borderless fixed-size EmbedMode::Preview for ViewportPreset::Custom(640, 480)
        #[derive(Props, Clone, PartialEq)]
        struct PreviewCustomProps {
            story: ErasedStory,
            query: StoryQuery,
        }

        fn preview_custom_harness(props: PreviewCustomProps) -> Element {
            rsx! {
                storybooxus::StoryStage {
                    story: props.story,
                    query: Some(props.query),
                    embed: EmbedMode::Preview,
                    ready: Some(true),
                }
            }
        }

        let custom_query = StoryQuery::new()
            .with_viewport(ViewportPreset::Custom(640, 480))
            .with_embed(EmbedMode::Preview);
        let mut custom_vdom = VirtualDom::new_with_props(
            preview_custom_harness,
            PreviewCustomProps {
                story: button,
                query: custom_query,
            },
        );
        custom_vdom.rebuild(&mut NoOpMutations);
        let custom_html = dioxus_ssr::render(&custom_vdom);
        assert!(
            audit_rendered_html(&custom_html).is_ok(),
            "Custom preview stage failed style_audit:\n{custom_html}"
        );
        assert!(custom_html.contains("data-story-stage=\"true\""));
        assert!(custom_html.contains("data-story-ready=\"true\""));
        assert!(custom_html.contains("data-story-embed=\"preview\""));
        assert!(custom_html.contains("width: 640px; height: 480px; overflow: hidden;"));
        assert!(custom_html.contains("padding: 0; margin: 0; border-radius: 0;"));
        // Verify outer and frame styles do not emit border in Preview mode (first two <div> tags)
        let mut opening_divs = custom_html.split("<div").skip(1);
        let outer_div = opening_divs
            .next()
            .and_then(|s| s.split('>').next())
            .expect("outer stage div");
        let frame_div = opening_divs
            .next()
            .and_then(|s| s.split('>').next())
            .expect("inner stage frame div");
        assert!(
            !outer_div.contains("border:") && !frame_div.contains("border:"),
            "Preview stage outer/frame must omit border, got:\nouter: {outer_div}\nframe: {frame_div}"
        );

        // 2. defer_web_query: true SSR frame 0 determinism (initial_query = None -> data-story-ready="false")
        #[derive(Props, Clone, PartialEq)]
        struct DeferProps {
            catalog: StoryCatalog,
        }

        fn defer_harness(props: DeferProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(EmbedMode::Preview),
                    defer_web_query: true,
                }
            }
        }

        let mut defer_vdom_a = VirtualDom::new_with_props(
            defer_harness,
            DeferProps {
                catalog: catalog.clone(),
            },
        );
        defer_vdom_a.rebuild(&mut NoOpMutations);
        let html_a = dioxus_ssr::render(&defer_vdom_a);

        let mut defer_vdom_b = VirtualDom::new_with_props(defer_harness, DeferProps { catalog });
        defer_vdom_b.rebuild(&mut NoOpMutations);
        let html_b = dioxus_ssr::render(&defer_vdom_b);

        assert_eq!(html_a, html_b, "defer_web_query frame 0 SSR must be deterministic");
        assert!(
            audit_rendered_html(&html_a).is_ok(),
            "defer_web_query SSR failed style_audit"
        );
        assert!(html_a.contains("data-story-stage=\"true\""));
        assert!(
            html_a.contains("data-story-ready=\"false\""),
            "defer_web_query frame 0 must emit data-story-ready=\"false\", got:\n{html_a}"
        );
        assert!(html_a.contains("data-story-slug=\"synthetic-button\""));
    }

    #[test]
    fn embedded_workbench_honors_external_dark_theme_and_passes_gpu_style_audit() {
        let catalog = build_catalog();
        let button = catalog.find("synthetic-button").expect("button story").clone();

        #[derive(Props, Clone, PartialEq)]
        struct DarkEmbedProps {
            story: ErasedStory,
        }

        fn dark_embed_harness(props: DarkEmbedProps) -> Element {
            rsx! {
                storybooxus::EmbeddedStoryWorkbench {
                    story: props.story,
                    embed: Some(EmbedMode::Full),
                    theme: Some(ThemeMode::Dark),
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(
            dark_embed_harness,
            DarkEmbedProps { story: button },
        );
        vdom.rebuild(&mut NoOpMutations);
        let html = dioxus_ssr::render(&vdom);

        assert!(
            audit_rendered_html(&html).is_ok(),
            "EmbeddedStoryWorkbench with theme=Dark failed style_audit:\n{html}"
        );
        assert!(html.contains("data-story-workbench=\"true\""));
        assert!(html.contains("data-theme=\"dark\""));
        assert!(html.contains("background-color: #0d0d0d"));
        assert!(html.contains("background-color: #121214"));
    }

    #[test]
    fn multi_story_workbench_icons_and_sidebar_pass_gpu_style_audit_without_web_link_attrs() {
        let catalog = build_catalog();
        assert!(catalog.stories().len() >= 2);

        #[derive(Props, Clone, PartialEq)]
        struct MultiProps {
            catalog: StoryCatalog,
        }

        fn multi_harness(props: MultiProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(EmbedMode::Full),
                    preview_href_base: None,
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(multi_harness, MultiProps { catalog });
        vdom.rebuild(&mut NoOpMutations);
        let html = dioxus_ssr::render(&vdom);

        if let Err(errs) = audit_rendered_html(&html) {
            panic!("Multi-story 3-pane StoryWorkbench failed style_audit:\n{errs:#?}\nHTML:\n{html}");
        }

        // 3-pane studio chrome: left tree sidebar, center canvas, right docked inspector, icons, flex switch, underline tabs
        assert!(html.contains("data-workbench-sidebar=\"true\""));
        assert!(html.contains("data-workbench-canvas=\"true\""));
        assert!(html.contains("data-workbench-inspector=\"true\""));
        assert!(html.contains("aria-label=\"Toggle story catalog sidebar\""));
        assert!(html.contains("aria-label=\"Toggle inspector panel\""));
        assert!(html.contains("aria-label=\"Reset story state and controls\""));
        assert!(html.contains("placeholder=\"Filter stories...\""));
        assert!(html.contains("<svg"));
        assert!(html.contains("data-viewport-readout=\"true\""));
        assert!(html.contains(">Responsive<"));
        assert!(html.contains("role=\"switch\""));
        assert!(!html.contains("border-bottom: 2px solid"));
        assert!(html.contains("data-panel-resize-handle=\"left\""));
        assert!(html.contains("data-panel-resize-handle=\"right\""));
        assert!(html.contains("data-panel-resize-handle=\"bottom\""));

        // Removed v1 clutter (Catalog text, Preview button, Presets/Substories strip, LTR toggle)
        assert!(!html.contains(">Catalog<"));
        assert!(!html.contains(">Preview<"));
        assert!(!html.contains(">Presets:<"));
        assert!(!html.contains(">Substories:<"));
        assert!(!html.contains(">LTR<"));

        // Strictly zero forbidden Web-only or style_audit-rejected attributes/styles
        assert!(!html.contains(" title="));
        assert!(!html.contains(" href="));
        assert!(!html.contains(" target="));
        assert!(!html.contains("currentColor"));
        assert!(!html.contains("background-image"));
        assert!(!html.contains("min("));
    }

    #[test]
    fn preview_embed_responsive_viewport_falls_back_to_exact_640x480_borderless() {
        let catalog = build_catalog();
        let button = catalog.find("synthetic-button").expect("button story").clone();

        #[derive(Props, Clone, PartialEq)]
        struct PreviewResponsiveProps {
            story: ErasedStory,
        }

        fn preview_responsive_harness(props: PreviewResponsiveProps) -> Element {
            rsx! {
                storybooxus::StoryStage {
                    story: props.story,
                    query: Some(
                        StoryQuery::new()
                            .with_viewport(ViewportPreset::Responsive)
                            .with_embed(EmbedMode::Preview),
                    ),
                    embed: EmbedMode::Preview,
                    ready: Some(true),
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(
            preview_responsive_harness,
            PreviewResponsiveProps { story: button },
        );
        vdom.rebuild(&mut NoOpMutations);
        let html = dioxus_ssr::render(&vdom);

        if let Err(errs) = audit_rendered_html(&html) {
            panic!("Responsive preview stage failed style_audit:\n{errs:#?}\nHTML:\n{html}");
        }

        assert!(html.contains("data-story-stage=\"true\""));
        assert!(html.contains("data-story-embed=\"preview\""));
        assert!(
            html.contains("width: 640px; height: 480px; overflow: hidden;"),
            "G20: Responsive preview must fall back to exact 640x480, got:\n{html}"
        );
        assert!(html.contains("padding: 0; margin: 0; border-radius: 0;"));
        let mut opening_divs = html.split("<div").skip(1);
        let outer_div = opening_divs
            .next()
            .and_then(|s| s.split('>').next())
            .expect("outer stage div");
        let frame_div = opening_divs
            .next()
            .and_then(|s| s.split('>').next())
            .expect("inner stage frame div");
        assert!(
            !outer_div.contains("border:") && !frame_div.contains("border:"),
            "Preview stage outer/frame must omit border"
        );
    }

    #[test]
    fn selected_slug_renders_requested_story_on_ssr_frame0_preserves_dark_theme_and_never_fires_callback() {
        use std::cell::Cell;
        use std::rc::Rc;

        let catalog = build_catalog();
        let callback_fires = Rc::new(Cell::new(0usize));

        #[derive(Props, Clone)]
        struct SelectedSlugProps {
            catalog: StoryCatalog,
            fires: Rc<Cell<usize>>,
        }

        impl PartialEq for SelectedSlugProps {
            fn eq(&self, other: &Self) -> bool {
                self.catalog == other.catalog && Rc::ptr_eq(&self.fires, &other.fires)
            }
        }

        fn selected_slug_harness(props: SelectedSlugProps) -> Element {
            let fires = Rc::clone(&props.fires);
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(EmbedMode::Full),
                    selected_slug: Some(String::from("synthetic-select")),
                    theme: Some(ThemeMode::Dark),
                    on_story_change: move |_slug: String| {
                        fires.set(fires.get() + 1);
                    },
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(
            selected_slug_harness,
            SelectedSlugProps {
                catalog,
                fires: Rc::clone(&callback_fires),
            },
        );
        vdom.rebuild(&mut NoOpMutations);
        let html = dioxus_ssr::render(&vdom);

        if let Err(errs) = audit_rendered_html(&html) {
            panic!("selected_slug StoryWorkbench failed style_audit:\n{errs:#?}");
        }

        assert!(
            html.contains("data-story-slug=\"synthetic-select\""),
            "expected synthetic-select on SSR frame 0, got:\n{html}"
        );
        assert!(html.contains("data-theme=\"dark\""));
        assert!(html.contains("background-color: #0d0d0d"));
        assert_eq!(
            callback_fires.get(),
            0,
            "on_story_change must not fire on initial prop mount"
        );
    }

    #[test]
    fn preview_href_base_renders_external_open_link_without_double_question_mark_and_omits_preview_button() {
        let catalog = build_catalog();
        let query = StoryQuery::new()
            .with_story("synthetic-button")
            .with_preset("compact-outline")
            .with_theme(ThemeMode::Dark);

        #[derive(Props, Clone, PartialEq)]
        struct PreviewHrefProps {
            catalog: StoryCatalog,
            query: StoryQuery,
        }

        fn preview_href_harness(props: PreviewHrefProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    initial_query: Some(props.query),
                    embed: Some(EmbedMode::Full),
                    selected_slug: Some(String::from("synthetic-button")),
                    preview_href_base: Some(String::from("/preview")),
                }
            }
        }

        let mut vdom = VirtualDom::new_with_props(
            preview_href_harness,
            PreviewHrefProps { catalog, query },
        );
        vdom.rebuild(&mut NoOpMutations);
        let html = dioxus_ssr::render(&vdom);

        assert!(
            html.contains("href=\"/preview/synthetic-button?"),
            "expected /preview/synthetic-button?... link, got:\n{html}"
        );
        assert!(
            !html.contains("??"),
            "preview href must never contain double '??':\n{html}"
        );
        assert!(
            !html.contains("story=synthetic-button"),
            "path-routed preview href must omit redundant story= param:\n{html}"
        );
        assert!(html.contains("target=\"_blank\""));
        assert!(html.contains("rel=\"noopener noreferrer\""));
        assert!(html.contains(">Open<"));
        assert!(
            !html.contains("aria-label=\"Enter chromeless preview mode\""),
            "in-place Preview toggle button must be replaced when preview_href_base is Some"
        );
    }
}

#[cfg(feature = "verify")]
mod v3_runtime_tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::core::NoOpMutations;
    use dioxus::prelude::*;
    use storybooxus::storycore::{
        ControlValue, EmbedMode, StoryControls, StoryEntryMeta, StoryFixture, StoryPreset,
        StoryQuery, ThemeMode, ViewportPreset, audit_rendered_html,
    };
    use storybooxus::{
        ControlsPanel, EmbeddedStoryWorkbench, ErasedStory, EventLogPanel,
        InspectorTab, StoryCatalog, StoryContext, StoryInstance, StoryStage, StoryTokens,
        StoryWorkbench, TypedStory, WorkbenchPalette, apply_query_to_story_instance,
        parity_manifest_json,
    };

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storybooxus::storycore")]
    struct MirrorState {
        #[story(control(label = "Label", library_value = "Hi"))]
        label: String,
        #[story(control(label = "Default value", library_value = "a", remount))]
        default_value: String,
        #[story(control(label = "Show handle", binding = "story_only"))]
        show_handle: bool,
        live_value: String,
        init_open: bool,
        live_open: bool,
    }

    impl Default for MirrorState {
        fn default() -> Self {
            Self {
                label: String::from("Hi"),
                default_value: String::from("a"),
                show_handle: false,
                live_value: String::from("a"),
                init_open: false,
                live_open: false,
            }
        }
    }

    thread_local! {
        static COUNTER: RefCell<Option<Signal<u32>>> = const { RefCell::new(None) };
        static THEME: RefCell<Option<Signal<ThemeMode>>> = const { RefCell::new(None) };
    }

    fn mirror_story(slug: &'static str) -> ErasedStory {
        mirror_story_as(slug, "Mirror", "Mirror")
    }

    fn mirror_story_as(
        slug: &'static str,
        title: &'static str,
        component_name: &'static str,
    ) -> ErasedStory {
        TypedStory::new(
            StoryEntryMeta {
                slug,
                title,
                category: "Test",
                description: "mirror",
                component_name,
                source_file: file!(),
                source_line: line!(),
                substories: &[],
            },
            MirrorState::default(),
            |state, ctx| {
                let tokens = ctx.tokens();
                let counter = use_signal(|| 0u32);
                COUNTER.with(|c| *c.borrow_mut() = Some(counter));
                let n = counter();
                rsx! {
                    div {
                        "data-canvas": "true",
                        style: "display: flex; background-color: {tokens.stage_bg}; border: 1px solid {tokens.border};",
                        "count:{n} label:{state.label}"
                    }
                }
            },
        )
        .with_preset(
            StoryPreset::new("p", "P")
                .with_control("default_value", ControlValue::Text(String::from("pp")))
                .with_control("label", ControlValue::Text(String::from("Pre"))),
        )
        .with_fixture(
            StoryFixture::new("open", "Open")
                .with_control("default_value", ControlValue::Text(String::from("c"))),
            |s| s.init_open = true,
        )
        .with_runtime_reset(|s| {
            s.live_value = s.default_value.clone();
            s.live_open = s.init_open;
        })
        .with_state_inspector(|s| {
            vec![
                (String::from("value"), s.live_value.clone()),
                (String::from("open"), s.live_open.to_string()),
            ]
        })
        .with_typed_codegen(|s, full| {
            if full {
                format!("Mirror {{ label: \"{}\", default: true }}", s.label)
            } else {
                format!("Mirror {{ label: \"{}\" }}", s.label)
            }
        })
        .erase()
    }

    fn render<P: Clone + 'static>(f: fn(P) -> Element, props: P) -> String {
        let mut vdom = VirtualDom::new_with_props(f, props);
        vdom.rebuild(&mut NoOpMutations);
        dioxus_ssr::render(&vdom)
    }

    #[derive(Clone)]
    struct CtxSlot(Rc<RefCell<Option<StoryContext>>>);
    impl PartialEq for CtxSlot {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[derive(Props, Clone, PartialEq)]
    struct MountProps {
        story: ErasedStory,
        slot: CtxSlot,
    }

    fn mount_harness(props: MountProps) -> Element {
        let rev = use_signal(|| 0u64);
        let epoch = use_signal(|| 0u64);
        let ctx = use_hook(|| {
            let c = StoryContext::new(props.story.instantiate(), Some(rev))
                .with_mount_epoch(Some(epoch));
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

    #[test]
    fn keyed_story_mount_really_remounts_and_resets_component_local_signal() {
        let story = mirror_story("mirror");
        let slot = CtxSlot(Rc::new(RefCell::new(None)));
        let mut vdom = VirtualDom::new_with_props(
            mount_harness,
            MountProps {
                story,
                slot: slot.clone(),
            },
        );
        vdom.rebuild(&mut NoOpMutations);
        let ctx = slot.0.borrow().clone().expect("ctx");
        assert!(dioxus_ssr::render(&vdom).contains("count:0"));

        vdom.in_runtime(|| COUNTER.with(|c| c.borrow().unwrap().set(5)));
        vdom.render_immediate(&mut NoOpMutations);
        assert!(dioxus_ssr::render(&vdom).contains("count:5"));

        // A plain revision bump keeps the component-local signal.
        vdom.in_runtime(|| ctx.bump());
        vdom.render_immediate(&mut NoOpMutations);
        assert!(dioxus_ssr::render(&vdom).contains("count:5"));

        // A mount-epoch bump performs a real unmount/remount.
        vdom.in_runtime(|| ctx.bump_mount_epoch());
        vdom.render_immediate(&mut NoOpMutations);
        let html = dioxus_ssr::render(&vdom);
        assert!(html.contains("count:0"), "remount must reset use_signal: {html}");

        // Fixture apply bumps the epoch as well.
        vdom.in_runtime(|| COUNTER.with(|c| c.borrow().unwrap().set(7)));
        vdom.render_immediate(&mut NoOpMutations);
        assert!(dioxus_ssr::render(&vdom).contains("count:7"));
        let story = mirror_story("mirror");
        let fixture = story.fixtures()[0].clone();
        vdom.in_runtime(|| ctx.apply_fixture(&fixture).unwrap());
        vdom.render_immediate(&mut NoOpMutations);
        assert!(dioxus_ssr::render(&vdom).contains("count:0"));
    }

    #[test]
    fn runtime_reset_syncs_live_mirror_on_remount_edit_fixture_and_preset() {
        let story = mirror_story("mirror");
        let ctx = StoryContext::headless(story.instantiate());
        ctx.with_instance(|inst| {
            assert_eq!(
                inst.inspect_state(),
                vec![
                    (String::from("value"), String::from("a")),
                    (String::from("open"), String::from("false"))
                ]
            );
        });

        // Mutate live mirror, then a remount control edit resyncs it.
        {
            let mut guard = ctx.try_borrow_instance_mut().unwrap();
            guard
                .as_any_mut()
                .downcast_mut::<StoryInstance<MirrorState>>()
                .unwrap()
                .state_mut()
                .live_value = String::from("stale");
        }
        ctx.set_control("default_value", ControlValue::Text(String::from("b")))
            .unwrap();
        ctx.sync_runtime_after_remount();
        let epoch_before = ctx.mount_epoch();
        ctx.bump_mount_epoch();
        assert_eq!(ctx.mount_epoch(), epoch_before + 1);
        assert_eq!(ctx.inspect_state()[0].1, "b");

        // Fixture apply runs init + runtime_reset.
        ctx.apply_fixture(&story.fixtures()[0]).unwrap();
        let state = ctx.inspect_state();
        assert_eq!(state[0].1, "c");
        assert_eq!(state[1].1, "true");
        ctx.with_instance(|inst| {
            assert_eq!(inst.active_fixture(), Some("open"));
            assert_eq!(inst.active_preset(), None);
        });

        // Preset apply runs runtime_reset (init_open is reset by the preset's control reset).
        ctx.apply_preset(&story.presets()[0]).unwrap();
        assert_eq!(ctx.inspect_state()[0].1, "pp");
        ctx.with_instance(|inst| assert_eq!(inst.active_fixture(), None));

        // Typed codegen wins over the fallback template.
        let code = ctx.render_codegen(None, true);
        assert!(code.contains("default: true"), "{code}");
    }

    #[derive(Props, Clone, PartialEq)]
    struct ThemeHarnessProps {
        catalog: StoryCatalog,
    }

    fn theme_harness(props: ThemeHarnessProps) -> Element {
        let mut theme = use_signal(|| ThemeMode::Light);
        THEME.with(|t| *t.borrow_mut() = Some(theme));
        rsx! {
            StoryWorkbench {
                catalog: props.catalog,
                embed: Some(EmbedMode::Full),
                theme: Some(theme()),
                on_theme_change: Callback::new(move |next| theme.set(next)),
            }
        }
    }

    #[test]
    fn controlled_theme_prop_rerenders_chrome_stage_and_story_tokens_in_same_pass() {
        let catalog = StoryCatalog::new().with_story(mirror_story("mirror"));
        let mut vdom = VirtualDom::new_with_props(theme_harness, ThemeHarnessProps { catalog });
        vdom.rebuild(&mut NoOpMutations);
        let light = dioxus_ssr::render(&vdom);
        let l = StoryTokens::LIGHT;
        let d = StoryTokens::DARK;
        assert!(light.contains("data-theme=\"light\""));
        assert!(light.contains(&format!("border: 1px solid {}", l.border)));
        assert!(!light.contains(&format!("border: 1px solid {}", d.border)));

        vdom.in_runtime(|| THEME.with(|t| t.borrow().unwrap().set(ThemeMode::Dark)));
        vdom.render_immediate(&mut NoOpMutations);
        let dark = dioxus_ssr::render(&vdom);
        assert_ne!(light, dark);
        assert!(!dark.contains("data-theme=\"light\""), "all theme attrs must flip");
        assert!(dark.contains("data-theme=\"dark\""));
        assert!(
            dark.contains(&format!("border: 1px solid {}", d.border)),
            "story canvas tokens must update in the same render pass"
        );
        assert!(!dark.contains(&format!("border: 1px solid {}", l.border)));
        assert!(audit_rendered_html(&dark).is_ok());
    }

    #[derive(Props, Clone, PartialEq)]
    struct ToggleProps {
        story: ErasedStory,
        theme: Option<ThemeMode>,
        with_cb: bool,
        embedded: bool,
        show_debug: bool,
        tab: InspectorTab,
    }

    fn toggle_harness(props: ToggleProps) -> Element {
        let cb = props.with_cb.then(|| Callback::new(|_: ThemeMode| {}));
        if props.embedded {
            rsx! {
                EmbeddedStoryWorkbench {
                    story: props.story,
                    embed: Some(EmbedMode::Full),
                    theme: props.theme,
                    on_theme_change: cb,
                    show_debug: props.show_debug,
                    initial_tab: props.tab,
                }
            }
        } else {
            rsx! {
                StoryWorkbench {
                    catalog: StoryCatalog::new().with_story(props.story),
                    embed: Some(EmbedMode::Full),
                    theme: props.theme,
                    on_theme_change: cb,
                    show_debug: props.show_debug,
                    initial_tab: props.tab,
                }
            }
        }
    }

    fn toggle_html(
        theme: Option<ThemeMode>,
        with_cb: bool,
        embedded: bool,
        show_debug: bool,
        tab: InspectorTab,
    ) -> String {
        render(
            toggle_harness,
            ToggleProps {
                story: mirror_story("mirror"),
                theme,
                with_cb,
                embedded,
                show_debug,
                tab,
            },
        )
    }

    #[test]
    fn theme_toggle_visibility_follows_controlled_ownership_for_both_workbenches() {
        const MARK: &str = "data-workbench-theme-toggle";
        for embedded in [false, true] {
            let tab = InspectorTab::Controls;
            let hidden = toggle_html(Some(ThemeMode::Dark), false, embedded, false, tab);
            assert!(!hidden.contains(MARK), "dead toggle must be hidden");
            let shown = toggle_html(Some(ThemeMode::Dark), true, embedded, false, tab);
            assert!(shown.contains(MARK), "embedded={embedded}: callback must show toggle");
            let uncontrolled = toggle_html(None, false, embedded, false, tab);
            assert!(uncontrolled.contains(MARK));
        }
    }

    #[test]
    fn show_debug_is_forwarded_by_embedded_workbench_and_gates_code_panel_sections() {
        for embedded in [false, true] {
            let off = toggle_html(None, false, embedded, false, InspectorTab::Code);
            assert!(off.contains("data-code-copy=\"true\""));
            assert!(!off.contains("Include Defaults"));
            assert!(!off.contains("URL Query"));
            assert!(!off.contains("CLI Flags"));
            assert!(!off.contains(">Fixtures<"));
            let on = toggle_html(None, false, embedded, true, InspectorTab::Code);
            assert!(on.contains("URL Query"), "embedded={embedded}");
            assert!(on.contains("CLI Flags"));
            assert!(on.contains(">Fixtures<"));
            assert!(on.contains("data-fixture-id=\"open\""));
            assert!(audit_rendered_html(&on).is_ok());
        }
    }

    #[test]
    fn fixture_precedence_and_full_mode_debug_gate() {
        let story = mirror_story("mirror");
        let both = StoryQuery::new().with_preset("p").with_fixture("open");

        let mut inst = story.instantiate();
        let diags = apply_query_to_story_instance(&story, inst.as_mut(), &both, EmbedMode::Preview);
        assert_eq!(inst.active_fixture(), Some("open"));
        assert_eq!(inst.active_preset(), None);
        assert!(diags.iter().any(|d| d.key == "preset"), "{diags:?}");

        let mut inst = story.instantiate();
        let diags = apply_query_to_story_instance(&story, inst.as_mut(), &both, EmbedMode::Full);
        assert_eq!(inst.active_fixture(), None);
        assert_eq!(inst.active_preset(), Some("p"));
        assert!(diags.iter().any(|d| d.key == "fixture"), "{diags:?}");

        let debug = both.clone().with_debug(true);
        let mut inst = story.instantiate();
        let _ = apply_query_to_story_instance(&story, inst.as_mut(), &debug, EmbedMode::Full);
        assert_eq!(inst.active_fixture(), Some("open"));

        let mut inst = story.instantiate();
        let unknown = StoryQuery::new().with_fixture("nope");
        let diags = apply_query_to_story_instance(&story, inst.as_mut(), &unknown, EmbedMode::Preview);
        assert!(diags.iter().any(|d| d.key == "fixture"));
    }

    #[derive(Props, Clone, PartialEq)]
    struct PanelProps {
        context: StoryContext,
    }

    fn controls_harness(props: PanelProps) -> Element {
        rsx! {
            ControlsPanel {
                context: props.context,
                palette: WorkbenchPalette::light(),
            }
        }
    }

    #[derive(Props, Clone, PartialEq)]
    struct StageCtxProps {
        story: ErasedStory,
        context: StoryContext,
    }

    fn stage_ctx_harness(props: StageCtxProps) -> Element {
        rsx! {
            StoryStage {
                story: props.story,
                embed: EmbedMode::Preview,
                context: Some(props.context),
            }
        }
    }

    #[test]
    fn controls_panel_has_no_modified_dot_or_reset_chrome() {
        let story = mirror_story("mirror");
        let preset = story.presets()[0].clone();
        let ctx = StoryContext::headless(story.instantiate());
        ctx.apply_preset(&preset).unwrap();

        let panel = |ctx: &StoryContext| {
            render(controls_harness, PanelProps { context: ctx.clone() })
        };
        let stage = |ctx: &StoryContext| {
            render(
                stage_ctx_harness,
                StageCtxProps {
                    story: story.clone(),
                    context: ctx.clone(),
                },
            )
        };
        assert!(stage(&ctx).contains("data-story-preset=\"p\""));

        ctx.set_control("label", ControlValue::Text(String::from("Edited")))
            .unwrap();
        let html = panel(&ctx);
        assert!(!html.contains("data-control-modified"), "{html}");
        assert!(!html.contains("data-control-reset"), "{html}");
        assert!(!html.contains("modified"), "{html}");
        assert!(!html.contains("aria-label=\"Reset Label\""), "{html}");
        assert!(!stage(&ctx).contains("data-story-preset"));
        assert!(audit_rendered_html(&html).is_ok());

        // StoryOnly controls are grouped under a bottom "Story" header.
        assert!(html.contains(">Story<"));
        assert!(html.find("show_handle").unwrap() > html.find("default_value").unwrap());
    }

    #[derive(Props, Clone, PartialEq)]
    struct CatalogProps {
        catalog: StoryCatalog,
        slug: Option<String>,
        theme: Option<ThemeMode>,
    }

    fn catalog_harness(props: CatalogProps) -> Element {
        rsx! {
            StoryWorkbench {
                catalog: props.catalog,
                embed: Some(EmbedMode::Full),
                selected_slug: props.slug,
                theme: props.theme,
                on_theme_change: Callback::new(|_: ThemeMode| {}),
            }
        }
    }

    fn csf_catalog() -> StoryCatalog {
        StoryCatalog::new()
            .with_story(mirror_story_as("button", "Default", "Button"))
            .with_story(mirror_story_as("button-link", "As Link", "Button"))
            .with_story(mirror_story_as("select", "Default", "Select"))
    }

    fn catalog_html(slug: Option<&str>, theme: Option<ThemeMode>) -> String {
        render(
            catalog_harness,
            CatalogProps {
                catalog: csf_catalog(),
                slug: slug.map(String::from),
                theme,
            },
        )
    }

    #[test]
    fn sidebar_groups_by_component_with_flat_single_story_rows() {
        let html = catalog_html(Some("button-link"), None);
        // Multi-story component: collapsible header + indented child titles.
        assert!(html.contains("data-sidebar-component=\"Button\""), "{html}");
        assert!(html.contains("data-sidebar-story-slug=\"button\""));
        assert!(html.contains("data-sidebar-story-slug=\"button-link\""));
        assert!(html.contains(">As Link<"));
        // Single-story component: uniform collapsible group header + indented child row.
        assert!(html.contains("data-sidebar-story-slug=\"select\""));
        assert!(html.contains("data-sidebar-component=\"Select\""), "{html}");
        assert!(html.contains(">Select<"));
        // Breadcrumb shows `{component} / {title}` for the 2+-story group.
        assert!(html.contains("Button / As Link"), "{html}");
        // Active row only.
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
        assert!(audit_rendered_html(&html).is_ok());

        let flat = catalog_html(Some("select"), None);
        assert!(flat.contains(">Select</span>"));
        assert!(!flat.contains("Select / "), "{flat}");
    }

    #[test]
    fn sidebar_filter_matches_component_title_and_slug() {
        use storybooxus::components::workbench::group_stories_by_component;
        let catalog = csf_catalog();
        let names = |needle: &str| -> Vec<(String, usize)> {
            group_stories_by_component(&catalog, needle)
                .into_iter()
                .map(|(n, e)| (n, e.len()))
                .collect()
        };
        assert_eq!(
            names(""),
            vec![(String::from("Button"), 2), (String::from("Select"), 1)]
        );
        assert_eq!(names("BUTTON"), vec![(String::from("Button"), 2)]);
        assert_eq!(names("as link"), vec![(String::from("Button"), 1)]);
        assert_eq!(names("button-link"), vec![(String::from("Button"), 1)]);
        assert_eq!(names("sel"), vec![(String::from("Select"), 1)]);
        assert!(names("zzz").is_empty());
    }

    #[test]
    fn workbench_has_no_modified_chrome() {
        let html = toggle_html(None, false, false, false, InspectorTab::Controls);
        assert!(!html.contains("modified"), "{html}");
        assert!(!html.contains("data-control-modified"));
        assert!(!html.contains("data-control-reset"));
    }

    #[test]
    fn theme_button_uses_action_polarity_icon() {
        let dark = catalog_html(None, Some(ThemeMode::Dark));
        assert!(dark.contains("data-theme-icon=\"sun\""), "{dark}");
        assert!(!dark.contains("data-theme-icon=\"moon\""));
        let light = catalog_html(None, Some(ThemeMode::Light));
        assert!(light.contains("data-theme-icon=\"moon\""), "{light}");
        assert!(!light.contains("data-theme-icon=\"sun\""));
    }

    #[test]
    fn brand_icon_renders_and_passes_audit() {
        let html = catalog_html(None, None);
        assert!(html.contains("data-storybooxus-icon=\"true\""), "{html}");
        assert!(html.contains("#00a8d6"));
        assert!(!html.contains(">S</span>"));
        assert!(!html.contains("currentColor"));
        assert!(audit_rendered_html(&html).is_ok(), "{:?}", audit_rendered_html(&html));
    }

    #[derive(Props, Clone, PartialEq)]
    struct VpProps {
        story: ErasedStory,
        viewport: ViewportPreset,
        embed: EmbedMode,
    }

    fn vp_harness(props: VpProps) -> Element {
        rsx! {
            StoryStage {
                story: props.story,
                query: Some(StoryQuery::new().with_viewport(props.viewport).with_embed(props.embed)),
                embed: props.embed,
            }
        }
    }

    #[test]
    fn stage_layout_left_anchors_flush_viewports_and_centers_device_frames() {
        let story = mirror_story("mirror");
        let html = |vp: ViewportPreset, embed: EmbedMode| {
            render(
                vp_harness,
                VpProps {
                    story: story.clone(),
                    viewport: vp,
                    embed,
                },
            )
        };
        for vp in [
            ViewportPreset::Responsive,
            ViewportPreset::Width(640),
            ViewportPreset::Desktop,
        ] {
            let h = html(vp, EmbedMode::Full);
            assert!(h.contains("align-items: flex-start"), "{vp:?}: {h}");
            assert!(h.contains("padding: 0;"), "{vp:?}: {h}");
            assert!(!h.contains("padding: 24px"), "{vp:?}: {h}");
            assert!(audit_rendered_html(&h).is_ok());
        }
        let w = html(ViewportPreset::Width(640), EmbedMode::Full);
        assert!(w.contains("border-right: 1px solid"), "{w}");
        assert!(w.contains("border-radius: 0"));
        for vp in [
            ViewportPreset::Mobile,
            ViewportPreset::Tablet,
            ViewportPreset::Custom(500, 400),
        ] {
            let h = html(vp, EmbedMode::Full);
            assert!(h.contains("padding: 24px"), "{vp:?}: {h}");
            assert!(h.contains("align-items: center"), "{vp:?}: {h}");
            assert!(h.contains("border-radius: 10px"), "{vp:?}: {h}");
        }
        let preview = html(ViewportPreset::Width(640), EmbedMode::Preview);
        assert!(preview.contains("width: 640px; height: 480px;"));
        assert!(preview.contains("padding: 0; margin: 0; border-radius: 0;"));
    }

    #[test]
    fn full_reset_reapplies_origin_fixture_and_preset() {
        use storybooxus::components::workbench::perform_full_reset;
        let story = mirror_story("mirror");

        let mut inst = story.instantiate();
        inst.apply_preset(&story.presets()[0]).unwrap();
        inst.set_control_value("label", ControlValue::Text(String::from("Edited")))
            .unwrap();
        assert_eq!(inst.active_preset(), None);
        let cell = Rc::new(RefCell::new(inst));
        perform_full_reset(&story, &cell);
        assert_eq!(cell.borrow().active_preset(), Some("p"));
        assert_eq!(cell.borrow().origin_preset(), Some("p"));

        let mut inst = story.instantiate();
        inst.apply_fixture(&story.fixtures()[0]).unwrap();
        let cell = Rc::new(RefCell::new(inst));
        perform_full_reset(&story, &cell);
        assert_eq!(cell.borrow().active_fixture(), Some("open"));
        assert_eq!(cell.borrow().origin_fixture(), Some("open"));

        let cell = Rc::new(RefCell::new(story.instantiate()));
        perform_full_reset(&story, &cell);
        assert_eq!(cell.borrow().active_preset(), None);
        assert_eq!(cell.borrow().active_fixture(), None);
    }

    #[test]
    fn bottom_dock_renders_rsx_code_directly_beside_right_controls() {
        for tab in [InspectorTab::Controls, InspectorTab::Code, InspectorTab::Events] {
            let html = toggle_html(None, false, false, false, tab);
            assert!(html.contains("data-workbench-bottom-panel=\"true\""), "{html}");
            assert!(html.contains("data-workbench-inspector=\"true\""));
            assert!(html.contains("aria-label=\"Hide code panel\""));
            assert!(html.contains("height: 240px"));
            assert!(html.contains("data-panel-resize-handle=\"bottom\""));
            assert!(html.contains("aria-orientation=\"horizontal\""));
            assert!(html.contains("Controls ("));
            assert!(html.contains(">RSX<"));
            assert!(html.contains("data-code-copy=\"true\""));
            assert!(!html.contains("Include Defaults"));
            assert!(!html.contains("role=\"tablist\""), "{html}");
            assert!(!html.contains("role=\"tab\""), "{html}");
            assert!(!html.contains("Events ("), "{html}");
            assert!(!html.contains("data-state-inspector"), "{html}");
            assert!(html.contains("role=\"switch\""), "controls render simultaneously");
            assert!(audit_rendered_html(&html).is_ok());
        }
        let dock = toggle_html(None, false, false, false, InspectorTab::Controls);
        let (bottom, right) = (
            dock.find("data-workbench-bottom-panel").unwrap(),
            dock.find("data-workbench-inspector").unwrap(),
        );
        assert!(bottom < right, "dock lives inside the center column before the inspector");
    }

    #[derive(Props, Clone, PartialEq)]
    struct ViewportProps {
        story: ErasedStory,
        embed: EmbedMode,
        resize: bool,
    }

    fn viewport_harness(props: ViewportProps) -> Element {
        rsx! {
            StoryStage {
                story: props.story,
                query: Some(
                    StoryQuery::new()
                        .with_viewport(ViewportPreset::Width(640))
                        .with_embed(props.embed),
                ),
                embed: props.embed,
                on_resize_start: if props.resize { Some(EventHandler::new(|_: MouseEvent| {})) } else { None },
            }
        }
    }

    #[test]
    fn width_viewport_in_full_and_preview_and_resize_handle() {
        let story = mirror_story("mirror");
        let full = render(
            viewport_harness,
            ViewportProps {
                story: story.clone(),
                embed: EmbedMode::Full,
                resize: false,
            },
        );
        assert!(full.contains("width: 640px; max-width: 100%; height: 100%;"), "{full}");
        assert!(!full.contains("data-stage-resize-handle"));
        assert!(!full.contains("translateZ"));
        assert!(audit_rendered_html(&full).is_ok());

        let preview = render(
            viewport_harness,
            ViewportProps {
                story: story.clone(),
                embed: EmbedMode::Preview,
                resize: true,
            },
        );
        assert!(preview.contains("width: 640px; height: 480px;"), "{preview}");
        assert!(!preview.contains("data-stage-resize-handle"));

        let handle = render(
            viewport_harness,
            ViewportProps {
                story,
                embed: EmbedMode::Full,
                resize: true,
            },
        );
        assert!(handle.contains("data-stage-resize-handle=\"true\""), "{handle}");
        assert!(handle.contains("aria-label=\"Resize stage width\""));
        assert!(handle.contains("cursor: col-resize"));
        assert!(audit_rendered_html(&handle).is_ok());
    }

    fn event_log_harness(props: PanelProps) -> Element {
        rsx! {
            EventLogPanel {
                context: props.context,
                palette: WorkbenchPalette::light(),
            }
        }
    }

    #[test]
    fn live_state_inspector_renders_above_event_log() {
        let story = mirror_story("mirror");
        let ctx = StoryContext::headless(story.instantiate());
        let html = render(event_log_harness, PanelProps { context: ctx });
        assert!(html.contains("data-state-inspector=\"true\""), "{html}");
        assert!(html.find("Live State").unwrap() < html.find("state log").unwrap());
    }

    #[test]
    fn parity_manifest_json_is_deterministic_sorted_and_host_neutral() {
        let a = mirror_story("zeta-mirror");
        let b = mirror_story("alpha-mirror");
        let catalog = StoryCatalog::new().with_story(a).with_story(b);
        let json = parity_manifest_json(&catalog);
        assert_eq!(json, parity_manifest_json(&catalog));
        assert!(!json.contains("source_file"));
        assert!(!json.contains("source_line"));
        assert!(json.find("alpha-mirror").unwrap() < json.find("zeta-mirror").unwrap());
        assert!(json.contains("\"rsx_default\""));
        assert!(json.contains("\"rsx_full\""));
        assert!(json.contains("default: true"));
        assert!(json.contains("\"inspect_state\""));
        assert!(json.contains("\"control_values\""));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let fixture = &value["entries"][0]["fixtures"][0];
        assert_eq!(fixture["id"], "open");
        assert_eq!(fixture["inspect_state"]["open"], "true");
        assert_eq!(fixture["inspect_state"]["value"], "c");
    }

    #[test]
    fn fixtures_are_hidden_from_sidebar_and_sweep_cleanly() {
        let story = mirror_story("mirror");
        assert_eq!(story.fixtures().len(), 1);
        let html = toggle_html(None, false, false, false, InspectorTab::Controls);
        assert!(!html.contains("Open</span>"), "fixtures must not appear in the tree");
        let report = storybooxus::run_story_suite(
            &[story],
            &storybooxus::VerifyConfig::default(),
        );
        assert!(report.is_ok(), "{}", report.to_summary_string());
    }

    #[test]
    fn copy_link_button_matches_web_feature_for_ssr_hydration_parity() {
        let html = toggle_html(None, false, false, false, InspectorTab::Controls);
        let has_copy_link = html.contains("data-workbench-copy-link=\"true\"");
        assert_eq!(
            has_copy_link,
            cfg!(feature = "web"),
            "copy_link_button SSR presence must match cfg!(feature = \"web\") for hydration parity"
        );
        assert!(
            !html.contains("title=\"Copy link\""),
            "copy_link_button must omit non-GPU-safe title attribute"
        );
    }

    #[test]
    fn panel_resize_sashes_mount_with_separator_semantics_and_omit_left_for_single_story() {
        let single_html = toggle_html(None, false, false, false, InspectorTab::Controls);
        assert!(audit_rendered_html(&single_html).is_ok());
        assert!(!single_html.contains("data-panel-resize-handle=\"left\""));
        assert!(single_html.contains("data-panel-resize-handle=\"right\""));
        assert!(single_html.contains("data-panel-resize-handle=\"bottom\""));
        assert!(single_html.contains("role=\"separator\""));
        assert!(single_html.contains("aria-orientation=\"vertical\""));
        assert!(single_html.contains("aria-orientation=\"horizontal\""));
        assert!(!single_html.contains("data-resize-overlay=\"true\""));
        assert!(!single_html.contains("border-bottom: 2px solid"));

        #[derive(Props, Clone, PartialEq)]
        struct MultiSashProps {
            catalog: StoryCatalog,
        }
        fn multi_sash_harness(props: MultiSashProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(EmbedMode::Full),
                }
            }
        }
        let multi_catalog = StoryCatalog::new()
            .with_story(mirror_story("alpha"))
            .with_story(mirror_story("beta"));
        let multi_html = render(multi_sash_harness, MultiSashProps { catalog: multi_catalog });
        assert!(audit_rendered_html(&multi_html).is_ok());
        assert!(multi_html.contains("data-panel-resize-handle=\"left\""));
        assert!(multi_html.contains("data-panel-resize-handle=\"right\""));
        assert!(multi_html.contains("data-panel-resize-handle=\"bottom\""));
        assert!(!multi_html.contains("data-resize-overlay=\"true\""));
        assert!(!multi_html.contains("border-bottom: 2px solid"));
    }

    #[test]
    fn narrow_pane_sidebar_inspector_and_controls_labels_contain_overflow_and_pass_style_audit() {
        #[derive(Props, Clone, PartialEq)]
        struct MultiContainmentProps {
            catalog: StoryCatalog,
        }
        fn multi_containment_harness(props: MultiContainmentProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(EmbedMode::Full),
                }
            }
        }

        let catalog = StoryCatalog::new()
            .with_story(mirror_story("alpha"))
            .with_story(mirror_story("beta"));
        let html = render(multi_containment_harness, MultiContainmentProps { catalog });

        if let Err(errs) = audit_rendered_html(&html) {
            panic!("Multi-story workbench narrow-pane containment failed style_audit:\n{errs:#?}");
        }

        // Sidebar container, sidebar tree scroll wrapper, and inspector scroll body all lock overflow-x: hidden
        let scroll_locks = html.matches("overflow-x: hidden; overflow-y: auto;").count();
        assert!(
            scroll_locks >= 3,
            "expected >= 3 narrow-pane scroll locks (sidebar, sidebar tree, inspector), found {scroll_locks}"
        );
        // ControlsPanel label rows and non-toggle header rows stay contained without disallowed text-overflow
        assert!(html.contains("height: 20px; min-width: 0; overflow: hidden;"));
        assert!(html.contains("min-width: 0; overflow: hidden; white-space: nowrap;"));
        assert!(html.contains("justify-content: space-between; gap: 8px; min-width: 0;"));
        assert!(html.contains("overflow-wrap: break-word;"));
        // CodePanel <pre> preserves its own horizontal scroll without soft-wrap
        assert!(html.contains("overflow-x: auto; white-space: pre;"));
        assert!(!html.contains("text-overflow"));
    }

    #[test]
    fn responsive_compact_medium_and_desktop_modes_pass_style_audit_and_interactive_overlay_contracts()
    {
        use std::any::Any;
        use std::collections::BTreeMap;
        use std::sync::Once;

        use dioxus::core::{BorrowedAttributeValue, ElementId, Event, WriteMutations};
        use dioxus::html::geometry::{
            ClientPoint, Coordinates, ElementPoint, PagePoint, ScreenPoint,
        };
        use dioxus::html::input_data::keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
        use dioxus::html::input_data::{MouseButton, MouseButtonSet};
        use dioxus::html::{
            AnimationData, BeforeInputData, CancelData, ClipboardData, CompositionData, DragData,
            FocusData, FormData, HasKeyboardData, HasMouseData, HtmlEventConverter, ImageData,
            InteractionElementOffset, InteractionLocation, KeyboardData, MediaData,
            ModifiersInteraction, MountedData, MouseData, PlatformEventData, PointerData,
            PointerInteraction, ResizeData, ScrollData, SelectionData, ToggleData, TouchData,
            TransitionData, VisibleData, WheelData, set_event_converter,
        };

        struct DummyEscapeKey;
        impl ModifiersInteraction for DummyEscapeKey {
            fn modifiers(&self) -> Modifiers {
                Modifiers::empty()
            }
        }
        impl HasKeyboardData for DummyEscapeKey {
            fn key(&self) -> Key {
                Key::Named(NamedKey::Escape)
            }
            fn code(&self) -> Code {
                Code::Escape
            }
            fn location(&self) -> Location {
                Location::Standard
            }
            fn is_auto_repeating(&self) -> bool {
                false
            }
            fn is_composing(&self) -> bool {
                false
            }
            fn as_any(&self) -> &dyn Any {
                self
            }
        }

        struct DummyMouse;
        impl InteractionLocation for DummyMouse {
            fn client_coordinates(&self) -> ClientPoint {
                ClientPoint::zero()
            }
            fn screen_coordinates(&self) -> ScreenPoint {
                ScreenPoint::zero()
            }
            fn page_coordinates(&self) -> PagePoint {
                PagePoint::zero()
            }
        }
        impl InteractionElementOffset for DummyMouse {
            fn element_coordinates(&self) -> ElementPoint {
                ElementPoint::zero()
            }
            fn coordinates(&self) -> Coordinates {
                Coordinates::new(
                    ScreenPoint::zero(),
                    ClientPoint::zero(),
                    ElementPoint::zero(),
                    PagePoint::zero(),
                )
            }
        }
        impl ModifiersInteraction for DummyMouse {
            fn modifiers(&self) -> Modifiers {
                Modifiers::empty()
            }
        }
        impl PointerInteraction for DummyMouse {
            fn held_buttons(&self) -> MouseButtonSet {
                MouseButtonSet::empty()
            }
            fn trigger_button(&self) -> Option<MouseButton> {
                Some(MouseButton::Primary)
            }
        }
        impl HasMouseData for DummyMouse {
            fn as_any(&self) -> &dyn Any {
                self
            }
        }

        struct TestEventConverter;
        impl HtmlEventConverter for TestEventConverter {
            fn convert_animation_data(&self, _: &PlatformEventData) -> AnimationData { unimplemented!() }
            fn convert_before_input_data(&self, _: &PlatformEventData) -> BeforeInputData { unimplemented!() }
            fn convert_cancel_data(&self, _: &PlatformEventData) -> CancelData { unimplemented!() }
            fn convert_clipboard_data(&self, _: &PlatformEventData) -> ClipboardData { unimplemented!() }
            fn convert_composition_data(&self, _: &PlatformEventData) -> CompositionData { unimplemented!() }
            fn convert_drag_data(&self, _: &PlatformEventData) -> DragData { unimplemented!() }
            fn convert_focus_data(&self, _: &PlatformEventData) -> FocusData { unimplemented!() }
            fn convert_form_data(&self, _: &PlatformEventData) -> FormData { unimplemented!() }
            fn convert_image_data(&self, _: &PlatformEventData) -> ImageData { unimplemented!() }
            fn convert_keyboard_data(&self, _: &PlatformEventData) -> KeyboardData {
                KeyboardData::from(DummyEscapeKey)
            }
            fn convert_media_data(&self, _: &PlatformEventData) -> MediaData { unimplemented!() }
            fn convert_mounted_data(&self, _: &PlatformEventData) -> MountedData { unimplemented!() }
            fn convert_mouse_data(&self, _: &PlatformEventData) -> MouseData {
                MouseData::from(DummyMouse)
            }
            fn convert_pointer_data(&self, _: &PlatformEventData) -> PointerData { unimplemented!() }
            fn convert_resize_data(&self, _: &PlatformEventData) -> ResizeData { unimplemented!() }
            fn convert_scroll_data(&self, _: &PlatformEventData) -> ScrollData { unimplemented!() }
            fn convert_selection_data(&self, _: &PlatformEventData) -> SelectionData { unimplemented!() }
            fn convert_toggle_data(&self, _: &PlatformEventData) -> ToggleData { unimplemented!() }
            fn convert_touch_data(&self, _: &PlatformEventData) -> TouchData { unimplemented!() }
            fn convert_transition_data(&self, _: &PlatformEventData) -> TransitionData { unimplemented!() }
            fn convert_visible_data(&self, _: &PlatformEventData) -> VisibleData { unimplemented!() }
            fn convert_wheel_data(&self, _: &PlatformEventData) -> WheelData { unimplemented!() }
        }

        static INIT_CONVERTER: Once = Once::new();
        INIT_CONVERTER.call_once(|| {
            set_event_converter(Box::new(TestEventConverter));
        });

        #[derive(Default, Clone)]
        struct DomNode {
            id: Option<ElementId>,
            attrs: Vec<(String, String)>,
            listeners: Vec<String>,
            children: Vec<usize>,
        }

        #[derive(Default)]
        struct ElementTracker {
            nodes: Vec<DomNode>,
            stack: Vec<usize>,
            by_id: BTreeMap<ElementId, usize>,
        }

        impl ElementTracker {
            fn alloc(&mut self, node: DomNode) -> usize {
                let idx = self.nodes.len();
                self.nodes.push(node);
                idx
            }

            fn deep_clone(&mut self, src: usize) -> usize {
                let attrs = self.nodes[src].attrs.clone();
                let src_children = self.nodes[src].children.clone();
                let mut cloned_children = Vec::with_capacity(src_children.len());
                for c in src_children {
                    cloned_children.push(self.deep_clone(c));
                }
                self.alloc(DomNode {
                    id: None,
                    attrs,
                    listeners: Vec::new(),
                    children: cloned_children,
                })
            }

            fn id_for(&self, event: &str, attr: &str, val: &str) -> ElementId {
                self.by_id
                    .iter()
                    .rev()
                    .find_map(|(&id, &idx)| {
                        let node = &self.nodes[idx];
                        (node.listeners.iter().any(|l| l == event)
                            && node.attrs.iter().any(|(k, v)| k == attr && v == val))
                        .then_some(id)
                    })
                    .unwrap_or_else(|| {
                        panic!("missing element with listener `{event}` and {attr}=\"{val}\"")
                    })
            }
        }

        impl WriteMutations for ElementTracker {
            fn can_cache_template_roots(&mut self) -> bool {
                false
            }
            fn push_id(&mut self, id: ElementId) {
                let idx = match self.by_id.get(&id).copied() {
                    Some(idx) => idx,
                    None => {
                        let idx = self.alloc(DomNode {
                            id: Some(id),
                            ..DomNode::default()
                        });
                        self.by_id.insert(id, idx);
                        idx
                    }
                };
                self.stack.push(idx);
            }
            fn child(&mut self, idx: usize) {
                let child_idx = self
                    .stack
                    .last()
                    .and_then(|&p| self.nodes[p].children.get(idx).copied())
                    .unwrap_or_else(|| self.alloc(DomNode::default()));
                if let Some(top) = self.stack.last_mut() {
                    *top = child_idx;
                } else {
                    self.stack.push(child_idx);
                }
            }
            fn pop(&mut self) {
                self.stack.pop();
            }
            fn create_element(&mut self, _tag: &str, _ns: Option<&str>) {
                let idx = self.alloc(DomNode::default());
                self.stack.push(idx);
            }
            fn create_text(&mut self, _value: &str) {
                let idx = self.alloc(DomNode::default());
                self.stack.push(idx);
            }
            fn clone(&mut self) {
                let idx = match self.stack.last().copied() {
                    Some(top) => self.deep_clone(top),
                    None => self.alloc(DomNode::default()),
                };
                if let Some(top) = self.stack.last_mut() {
                    *top = idx;
                } else {
                    self.stack.push(idx);
                }
            }
            fn append_children(&mut self, m: usize) {
                let start = self.stack.len().saturating_sub(m);
                let kids: Vec<usize> = self.stack.drain(start..).collect();
                if let Some(&parent) = self.stack.last() {
                    self.nodes[parent].children.extend(kids);
                }
            }
            fn replace_with(&mut self, m: usize) {
                let start = self.stack.len().saturating_sub(m.saturating_add(1));
                self.stack.truncate(start);
            }
            fn insert_after(&mut self, m: usize) {
                let start = self.stack.len().saturating_sub(m);
                self.stack.truncate(start);
            }
            fn insert_before(&mut self, m: usize) {
                let start = self.stack.len().saturating_sub(m);
                self.stack.truncate(start);
            }
            fn set_attribute(
                &mut self,
                name: &str,
                _ns: Option<&str>,
                value: BorrowedAttributeValue<'_>,
            ) {
                if let (Some(&top), BorrowedAttributeValue::Text(txt)) = (self.stack.last(), value)
                {
                    let attrs = &mut self.nodes[top].attrs;
                    if let Some(existing) = attrs.iter_mut().find(|(k, _)| k == name) {
                        existing.1 = String::from(txt);
                    } else {
                        attrs.push((String::from(name), String::from(txt)));
                    }
                }
            }
            fn set_text(&mut self, _value: &str) {}
            fn add_event_listener(&mut self, name: &str) {
                if let Some(&top) = self.stack.last() {
                    self.nodes[top].listeners.push(String::from(name));
                }
            }
            fn remove_event_listener(&mut self, name: &str) {
                if let Some(&top) = self.stack.last() {
                    self.nodes[top].listeners.retain(|l| l != name);
                }
            }
            fn remove(&mut self) {
                if let Some(top) = self.stack.pop()
                    && let Some(id) = self.nodes[top].id
                {
                    self.by_id.remove(&id);
                }
            }
            fn set_id(&mut self, id: ElementId) {
                if let Some(&top) = self.stack.last() {
                    self.nodes[top].id = Some(id);
                    self.by_id.insert(id, top);
                }
            }
        }

        #[derive(Props, Clone, PartialEq)]
        struct ResponsiveProps {
            catalog: StoryCatalog,
            viewport_width: Option<u32>,
        }

        fn responsive_harness(props: ResponsiveProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(EmbedMode::Full),
                    viewport_width: props.viewport_width,
                }
            }
        }

        let click = || {
            Event::new(
                Rc::new(PlatformEventData::new(Box::new(()))) as Rc<dyn Any>,
                true,
            )
        };
        let escape = || {
            Event::new(
                Rc::new(PlatformEventData::new(Box::new(()))) as Rc<dyn Any>,
                true,
            )
        };

        let multi_catalog = StoryCatalog::new()
            .with_story(mirror_story_as("alpha", "Alpha", "Alpha"))
            .with_story(mirror_story_as("beta", "Beta", "Beta"));

        // 1. Desktop (viewport_width: None) zero-regression
        let desktop_html = render(
            responsive_harness,
            ResponsiveProps {
                catalog: multi_catalog.clone(),
                viewport_width: None,
            },
        );
        assert!(audit_rendered_html(&desktop_html).is_ok());
        assert!(desktop_html.contains("data-layout-mode=\"desktop\""));
        assert!(!desktop_html.contains("min-height: 540px"));
        assert!(desktop_html.contains("position: relative; z-index: 0;"));
        assert!(desktop_html.contains("data-workbench-sidebar=\"true\""));
        assert!(desktop_html.contains("data-workbench-inspector=\"true\""));
        assert!(desktop_html.contains("data-workbench-bottom-panel=\"true\""));
        assert!(desktop_html.contains("data-panel-resize-handle=\"left\""));
        assert!(desktop_html.contains("data-panel-resize-handle=\"right\""));
        assert!(desktop_html.contains("data-panel-resize-handle=\"bottom\""));

        // 2. Compact (viewport_width: Some(390)): closed -> nav drawer -> sheet (mutual exclusion) -> tabs -> Escape
        let mut compact_vdom = VirtualDom::new_with_props(
            responsive_harness,
            ResponsiveProps {
                catalog: multi_catalog.clone(),
                viewport_width: Some(390),
            },
        );
        let mut tracker = ElementTracker::default();
        compact_vdom.rebuild(&mut tracker);
        let closed_html = dioxus_ssr::render(&compact_vdom);
        if let Err(errs) = audit_rendered_html(&closed_html) {
            panic!("Compact closed state failed style_audit:\n{errs:#?}");
        }
        assert!(closed_html.contains("data-layout-mode=\"compact\""));
        assert!(closed_html.contains("data-workbench-compact-header=\"true\""));
        assert!(closed_html.contains("data-workbench-canvas=\"true\""));
        assert!(!closed_html.contains("min-height: 540px"));
        assert!(!closed_html.contains("data-panel-resize-handle="));
        assert!(!closed_html.contains("data-stage-resize-handle="));
        assert!(!closed_html.contains("data-workbench-sidebar="));
        assert!(!closed_html.contains("data-workbench-inspector="));
        assert!(!closed_html.contains("data-workbench-bottom-panel="));
        assert!(!closed_html.contains("data-story-overlay-scrim="));
        let find_button_tag = |html: &str, needle: &str| -> String {
            let pos = html
                .find(needle)
                .unwrap_or_else(|| panic!("missing `{needle}` in HTML"));
            let start = html[..pos].rfind("<button").expect("opening <button");
            let end = html[pos..].find('>').expect("closing >") + pos;
            html[start..=end].to_string()
        };
        let compact_nav_btn = find_button_tag(&closed_html, "Toggle story catalog sidebar");
        assert!(
            compact_nav_btn.contains("aria-pressed=\"false\""),
            "Compact nav toggle must start with aria-pressed=\"false\", got: {compact_nav_btn}"
        );
        let compact_sheet_btn = find_button_tag(&closed_html, "data-workbench-mobile-sheet-toggle");
        assert!(
            compact_sheet_btn.contains("aria-pressed=\"false\""),
            "Compact sheet toggle must start with aria-pressed=\"false\", got: {compact_sheet_btn}"
        );

        // Open MobileNavDrawer via sidebar toggle button
        let nav_toggle_id = tracker.id_for("click", "aria-label", "Toggle story catalog sidebar");
        let sheet_toggle_id =
            tracker.id_for("click", "data-workbench-mobile-sheet-toggle", "true");
        compact_vdom
            .runtime()
            .handle_event("click", click(), nav_toggle_id);
        compact_vdom.render_immediate(&mut tracker);
        let nav_open_html = dioxus_ssr::render(&compact_vdom);
        if let Err(errs) = audit_rendered_html(&nav_open_html) {
            panic!("Compact open MobileNavDrawer failed style_audit:\n{errs:#?}");
        }
        assert!(nav_open_html.contains("data-story-overlay-scrim=\"true\""));
        assert!(nav_open_html.contains("data-story-mobile-nav=\"open\""));
        assert!(nav_open_html.contains("role=\"dialog\""));
        assert!(nav_open_html.contains("aria-modal=\"true\""));
        assert!(!nav_open_html.contains("data-story-mobile-sheet="));

        // Open MobileInspectorSheet while nav drawer is open -> mutual exclusion closes nav drawer
        compact_vdom
            .runtime()
            .handle_event("click", click(), sheet_toggle_id);
        compact_vdom.render_immediate(&mut tracker);
        let sheet_controls_html = dioxus_ssr::render(&compact_vdom);
        if let Err(errs) = audit_rendered_html(&sheet_controls_html) {
            panic!("Compact open MobileInspectorSheet (Controls) failed style_audit:\n{errs:#?}");
        }
        assert!(!sheet_controls_html.contains("data-story-mobile-nav="));
        assert!(sheet_controls_html.contains("data-story-overlay-scrim=\"true\""));
        assert!(sheet_controls_html.contains("data-story-mobile-sheet=\"open\""));
        assert!(sheet_controls_html.contains("role=\"tablist\""));
        assert!(sheet_controls_html.contains("role=\"switch\""));

        // Switch sheet tabs: Code and Events
        let code_tab_id = tracker.id_for("click", "data-mobile-sheet-tab", "code");
        compact_vdom
            .runtime()
            .handle_event("click", click(), code_tab_id);
        compact_vdom.render_immediate(&mut tracker);
        let sheet_code_html = dioxus_ssr::render(&compact_vdom);
        if let Err(errs) = audit_rendered_html(&sheet_code_html) {
            panic!("Compact MobileInspectorSheet (Code) failed style_audit:\n{errs:#?}");
        }
        assert!(sheet_code_html.contains("data-code-copy=\"true\""));

        let events_tab_id = tracker.id_for("click", "data-mobile-sheet-tab", "events");
        compact_vdom
            .runtime()
            .handle_event("click", click(), events_tab_id);
        compact_vdom.render_immediate(&mut tracker);
        let sheet_events_html = dioxus_ssr::render(&compact_vdom);
        if let Err(errs) = audit_rendered_html(&sheet_events_html) {
            panic!("Compact MobileInspectorSheet (Events) failed style_audit:\n{errs:#?}");
        }
        assert!(sheet_events_html.contains("aria-label=\"Clear event log\""));

        // Escape dismisses MobileInspectorSheet
        let sheet_dialog_id = tracker.id_for("keydown", "data-story-mobile-sheet", "open");
        compact_vdom
            .runtime()
            .handle_event("keydown", escape(), sheet_dialog_id);
        compact_vdom.render_immediate(&mut tracker);
        let after_sheet_esc = dioxus_ssr::render(&compact_vdom);
        assert!(!after_sheet_esc.contains("data-story-mobile-sheet="));
        assert!(!after_sheet_esc.contains("data-story-overlay-scrim="));

        // Re-open nav drawer -> Escape dismisses it
        compact_vdom
            .runtime()
            .handle_event("click", click(), nav_toggle_id);
        compact_vdom.render_immediate(&mut tracker);
        let nav_dialog_id = tracker.id_for("keydown", "data-story-mobile-nav", "open");
        compact_vdom
            .runtime()
            .handle_event("keydown", escape(), nav_dialog_id);
        compact_vdom.render_immediate(&mut tracker);
        let after_nav_esc = dioxus_ssr::render(&compact_vdom);
        assert!(!after_nav_esc.contains("data-story-mobile-nav="));
        assert!(!after_nav_esc.contains("data-story-overlay-scrim="));

        // Re-open nav drawer -> re-clicking active story ("alpha") still auto-closes nav drawer
        compact_vdom
            .runtime()
            .handle_event("click", click(), nav_toggle_id);
        compact_vdom.render_immediate(&mut tracker);
        let active_row_id = tracker.id_for("click", "data-sidebar-story-slug", "alpha");
        compact_vdom
            .runtime()
            .handle_event("click", click(), active_row_id);
        compact_vdom.render_immediate(&mut tracker);
        let after_reclick = dioxus_ssr::render(&compact_vdom);
        assert!(!after_reclick.contains("data-story-mobile-nav="));
        assert!(!after_reclick.contains("data-story-overlay-scrim="));

        // 3. Medium (viewport_width: Some(768)): drawer closed by default, right inspector clamped <= 300px
        let mut medium_vdom = VirtualDom::new_with_props(
            responsive_harness,
            ResponsiveProps {
                catalog: multi_catalog,
                viewport_width: Some(768),
            },
        );
        let mut medium_tracker = ElementTracker::default();
        medium_vdom.rebuild(&mut medium_tracker);
        let medium_html = dioxus_ssr::render(&medium_vdom);
        if let Err(errs) = audit_rendered_html(&medium_html) {
            panic!("Medium workbench failed style_audit:\n{errs:#?}");
        }
        assert!(medium_html.contains("data-layout-mode=\"medium\""));
        assert!(!medium_html.contains("data-workbench-compact-header="));
        assert!(!medium_html.contains("data-panel-resize-handle=\"left\""));
        assert!(!medium_html.contains("data-workbench-sidebar="));
        assert!(medium_html.contains("data-panel-resize-handle=\"right\""));
        assert!(medium_html.contains("data-panel-resize-handle=\"bottom\""));
        assert!(medium_html.contains("data-workbench-inspector=\"true\""));
        assert!(
            medium_html.contains("width: 300px;"),
            "Medium right inspector must clamp default 320px to 300px"
        );
        assert!(
            !medium_html.contains("width: 320px;"),
            "Medium right inspector must not emit unclamped 320px width"
        );
        let medium_nav_btn = find_button_tag(&medium_html, "Toggle story catalog sidebar");
        assert!(
            medium_nav_btn.contains("aria-pressed=\"false\""),
            "Medium nav toggle must report aria-pressed=\"false\" when drawer is closed, got: {medium_nav_btn}"
        );

        // Opening nav drawer in Medium mounts MobileNavDrawer + scrim alongside clamped inspector
        let med_nav_toggle =
            medium_tracker.id_for("click", "aria-label", "Toggle story catalog sidebar");
        medium_vdom
            .runtime()
            .handle_event("click", click(), med_nav_toggle);
        medium_vdom.render_immediate(&mut medium_tracker);
        let medium_drawer_html = dioxus_ssr::render(&medium_vdom);
        if let Err(errs) = audit_rendered_html(&medium_drawer_html) {
            panic!("Medium open MobileNavDrawer failed style_audit:\n{errs:#?}");
        }
        assert!(medium_drawer_html.contains("data-story-mobile-nav=\"open\""));
        assert!(medium_drawer_html.contains("data-story-overlay-scrim=\"true\""));
        assert!(medium_drawer_html.contains("width: 300px;"));

        // 4. EmbeddedStoryWorkbench forwards viewport_width cleanly (single story omits nav toggle)
        #[derive(Props, Clone, PartialEq)]
        struct EmbeddedCompactProps {
            story: ErasedStory,
        }
        fn embedded_compact_harness(props: EmbeddedCompactProps) -> Element {
            rsx! {
                EmbeddedStoryWorkbench {
                    story: props.story,
                    embed: Some(EmbedMode::Full),
                    viewport_width: Some(390),
                }
            }
        }
        let embedded_html = render(
            embedded_compact_harness,
            EmbeddedCompactProps {
                story: mirror_story("single"),
            },
        );
        assert!(audit_rendered_html(&embedded_html).is_ok());
        assert!(embedded_html.contains("data-layout-mode=\"compact\""));
        assert!(!embedded_html.contains("Toggle story catalog sidebar"));
    }
}
