//! Plain Dioxus GPU-safe workbench and embeddable stage components.

pub mod code_panel;
pub mod controls_panel;
pub mod event_log_panel;
pub mod icons;
pub(crate) mod mobile_chrome;
pub mod stage;
pub mod styles;
pub mod workbench;

use dioxus::prelude::{Key, KeyboardEvent, Modifiers, ModifiersInteraction, NamedKey};

pub use crate::components::code_panel::CodePanel;
pub use crate::components::controls_panel::ControlsPanel;
pub use crate::components::event_log_panel::EventLogPanel;
pub use crate::components::stage::{StoryStage, StorySubstory};
pub use crate::components::styles::{WorkbenchPalette, WorkbenchTheme};
pub use crate::components::workbench::{EmbeddedStoryWorkbench, InspectorTab, StoryWorkbench};

/// Returns `true` when `evt` is an unmodified Enter or Space key activation
/// (ignoring IME composition and Alt/Ctrl/Meta modifiers).
pub(crate) fn is_button_activation_key(evt: &KeyboardEvent) -> bool {
    if evt.is_composing() {
        return false;
    }
    let mods = evt.modifiers();
    if mods.contains(Modifiers::ALT)
        || mods.contains(Modifiers::CONTROL)
        || mods.contains(Modifiers::META)
    {
        return false;
    }
    match evt.key() {
        Key::Named(NamedKey::Enter) => true,
        Key::Character(ref s) if s == " " => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{StoryCatalog, TypedStory};
    use dioxus::core::NoOpMutations;
    use dioxus::prelude::*;
    use storycore::{
        CodegenTemplate, ControlColor, ControlValue, EmbedMode, StoryChoice, StoryControls,
        StoryEntryMeta, StoryPreset, SubstoryMeta, audit_rendered_html,
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
    #[story(crate = "::storycore")]
    enum AllKindTone {
        #[default]
        Primary,
        Secondary,
        Danger,
    }

    #[derive(Debug, Clone, PartialEq, StoryControls)]
    #[story(crate = "::storycore")]
    struct AllKindsState {
        #[story(control(label = "Disabled", library_value = false))]
        disabled: bool,
        #[story(control(label = "Tone", library_value = AllKindTone::Primary))]
        tone: AllKindTone,
        #[story(control(label = "Count", min = 0, max = 100, step = 1, library_value = 10))]
        count: i32,
        #[story(control(label = "Opacity", min = 0.0, max = 1.0, step = 0.1, range, library_value = 1.0))]
        opacity: f64,
        #[story(control(label = "Label", library_value = "Default Label"))]
        label: String,
        #[story(control(label = "Accent"))]
        accent: ControlColor,
    }

    impl Default for AllKindsState {
        fn default() -> Self {
            Self {
                disabled: false,
                tone: AllKindTone::Primary,
                count: 25, // intentionally != library_value (10) so elision keeps `count`
                opacity: 1.0,
                label: String::from("Default Label"),
                accent: ControlColor::from_hex("#2563eb").expect("valid hex"),
            }
        }
    }

    const ALL_SUBS: &[SubstoryMeta] = &[
        SubstoryMeta::new("default", "Default", "Base variant"),
        SubstoryMeta::new("compact", "Compact", "Tight layout"),
    ];

    fn make_all_kinds_story() -> crate::story::ErasedStory {
        TypedStory::new(
            StoryEntryMeta {
                slug: "all-kinds-story",
                title: "All Kinds Story",
                category: "Primitives",
                description: "Exercises all 6 ControlKind editors",
                component_name: "AllKindsWidget",
                source_file: "src/stories/all_kinds.rs",
                source_line: 42,
                substories: ALL_SUBS,
            },
            AllKindsState::default(),
            |state, _ctx| {
                let hex = state.accent.to_compact_hex();
                rsx! {
                    StorySubstory {
                        key_id: "default".to_string(),
                        title: "Default".to_string(),
                        component_name: Some("AllKindsWidget".to_string()),
                        source_file: Some("src/stories/all_kinds.rs".to_string()),
                        source_line: Some(50),
                        div {
                            style: "display: flex; flex-direction: row; gap: 8px; padding: 8px; background-color: {hex}; color: #ffffff; border-radius: 6px;",
                            span { "{state.label}" }
                            span { "{state.count}" }
                        }
                    }
                }
            },
        )
        .with_preset(
            StoryPreset::new("danger-disabled", "Danger Disabled")
                .with_substory("compact")
                .with_control("disabled", ControlValue::Boolean(true))
                .with_control("tone", ControlValue::Choice(String::from("danger"))),
        )
        .with_codegen(
            CodegenTemplate::rsx_element("AllKindsWidget").with_children("\"Hello\""),
        )
        .erase()
    }

    fn render_workbench_ssr(embed: EmbedMode, tab: InspectorTab) -> String {
        #[derive(Props, Clone, PartialEq)]
        struct HarnessProps {
            catalog: StoryCatalog,
            embed: EmbedMode,
            tab: InspectorTab,
        }

        fn harness(props: HarnessProps) -> Element {
            rsx! {
                StoryWorkbench {
                    catalog: props.catalog,
                    embed: Some(props.embed),
                    initial_tab: props.tab,
                }
            }
        }

        let catalog = StoryCatalog::new().with_story(make_all_kinds_story());
        let mut vdom = VirtualDom::new_with_props(
            harness,
            HarnessProps {
                catalog,
                embed,
                tab,
            },
        );
        vdom.rebuild(&mut NoOpMutations);
        dioxus_ssr::render(&vdom)
    }

    #[test]
    fn full_workbench_controls_passes_gpu_style_audit_and_emits_required_attrs() {
        let html = render_workbench_ssr(EmbedMode::Full, InspectorTab::Controls);

        if let Err(errs) = audit_rendered_html(&html) {
            panic!("Full workbench (Controls) failed style_audit:\n{errs:#?}\nHTML:\n{html}");
        }

        assert!(html.contains("data-story-slug=\"all-kinds-story\""));
        assert!(html.contains("data-lens-component=\"AllKindsWidget\""));
        assert!(html.contains("data-lens-source=\"src/stories/all_kinds.rs:42\""));
        assert!(html.contains("type=\"button\""));
        assert!(html.contains("tabindex=\"0\""));
        assert!(html.contains("role=\"switch\""));
        assert!(html.contains("role=\"radio\""));
        assert!(html.contains("type=\"number\""));
        assert!(html.contains("type=\"text\""));
        assert!(html.contains("aria-valuemin="));
        assert!(html.contains("aria-valuemax="));
        assert!(html.contains("aria-valuenow="));
        assert!(!html.contains("modified"));
        assert!(!html.contains("data-control-modified"));

        // Strictly zero forbidden HTML attributes on a GPU-safe canvas
        assert!(!html.contains(" min="));
        assert!(!html.contains(" max="));
        assert!(!html.contains(" step="));
        assert!(!html.contains(" checked="));
        assert!(!html.contains(" selected="));
    }

    fn strip_html_tags(html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut in_tag = false;
        for ch in html.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => out.push(ch),
                _ => {}
            }
        }
        out
    }

    #[test]
    fn full_workbench_bottom_code_dock_passes_audit_and_elides_library_defaults() {
        for tab in [InspectorTab::Controls, InspectorTab::Code, InspectorTab::Events] {
            let html = render_workbench_ssr(EmbedMode::Full, tab);
            if let Err(errs) = audit_rendered_html(&html) {
                panic!("Full workbench ({tab:?}) failed style_audit:\n{errs:#?}");
            }
            assert!(html.contains("data-workbench-bottom-panel=\"true\""));
            assert!(html.contains("data-code-highlighted=\"true\""));
            assert!(html.contains("data-hl-token=\"hl-num\""));
            // `count: 25` differs from `library_value = 10` so it MUST be emitted;
            // `disabled: false` equals `library_value = false` so it MUST be elided.
            let plain = strip_html_tags(&html);
            assert!(plain.contains("AllKindsWidget"));
            assert!(plain.contains("count: 25"));
            assert!(!plain.contains("disabled: false"));
            assert!(!plain.contains("label: \"Default Label\""));
            // Bottom dock is RSX Code-only: no Events tab bar or EventLog inside StoryWorkbench.
            assert!(!html.contains("role=\"tablist\""));
            assert!(!html.contains("Events ("));
            assert!(!html.contains("data-state-inspector"));
        }
    }

    #[test]
    fn preview_mode_renders_chromeless_stage_and_passes_gpu_style_audit() {
        let html = render_workbench_ssr(EmbedMode::Preview, InspectorTab::Controls);

        if let Err(errs) = audit_rendered_html(&html) {
            panic!("Preview mode failed style_audit:\n{errs:#?}\nHTML:\n{html}");
        }

        assert!(html.contains("data-story-slug=\"all-kinds-story\""));
        assert!(html.contains("data-story-embed=\"preview\""));
        assert!(html.contains("data-lens-component=\"AllKindsWidget\""));
        assert!(html.contains("data-lens-source=\"src/stories/all_kinds.rs:42\""));
        assert!(!html.contains("data-story-workbench=\"true\""));
        // G20: Responsive viewport in Preview mode falls back to exact 640x480
        assert!(html.contains("width: 640px; height: 480px; overflow: hidden;"));
    }

    #[test]
    fn full_reset_clears_runtime_state_and_events_while_preserving_preset_and_dark_theme() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use storycore::{PresentationSpec, ThemeMode};

        #[derive(Debug, Clone, PartialEq, StoryControls)]
        #[story(crate = "::storycore")]
        struct ResetTestState {
            #[story(control(label = "Label", library_value = "Continue"))]
            label: String,
            #[story(control(label = "Disabled", library_value = false))]
            disabled: bool,
            /// Non-control runtime state (must reset back to 0 on Full Reset).
            clicks: u32,
        }

        impl Default for ResetTestState {
            fn default() -> Self {
                Self {
                    label: String::from("Continue"),
                    disabled: false,
                    clicks: 0,
                }
            }
        }

        let story = TypedStory::new(
            StoryEntryMeta {
                slug: "reset-button",
                title: "Reset Button",
                category: "Actions",
                description: "Tests G19 Full Reset",
                component_name: "ResetButton",
                source_file: "src/stories/reset.rs",
                source_line: 10,
                substories: &[],
            },
            ResetTestState::default(),
            |state, _ctx| {
                rsx! {
                    div { "{state.label}: {state.clicks}" }
                }
            },
        )
        .with_preset(
            StoryPreset::new("disabled-preset", "Disabled Preset")
                .with_control("label", ControlValue::Text(String::from("Blocked")))
                .with_control("disabled", ControlValue::Boolean(true)),
        )
        .with_action("click", |s, log| {
            let before = s.clicks.to_string();
            s.clicks += 1;
            let after = s.clicks.to_string();
            log.record_transition(0, "click", before, after, None);
            Ok(())
        })
        .erase();

        let mut inst = story.instantiate();
        inst.apply_preset(&story.presets()[0]).expect("apply preset");
        inst.set_presentation(PresentationSpec::new().with_theme(ThemeMode::Dark));

        // Mutate a control (which clears inst.active_preset() -> None) and mutate runtime clicks + event log
        inst.set_control_value("label", ControlValue::Text(String::from("Edited")))
            .expect("edit label");
        inst.invoke_action("click").expect("click 1");
        inst.invoke_action("click").expect("click 2");
        assert_eq!(inst.active_preset(), None);
        assert!(!inst.event_log().is_empty());

        let cell: Rc<RefCell<Box<dyn crate::controller::DynStoryInstance>>> =
            Rc::new(RefCell::new(inst));

        // Execute G19 Full Reset; origin preset is read from the live instance.
        workbench::perform_full_reset(&story, &cell);

        let guard = cell.borrow();
        let concrete = guard
            .as_any()
            .downcast_ref::<crate::controller::StoryInstance<ResetTestState>>()
            .expect("downcast ResetTestState");

        // 1. Non-control runtime state reset to 0
        assert_eq!(concrete.state().clicks, 0);
        // 2. Event log cleared
        assert!(guard.event_log().is_empty());
        // 3. Active preset and its control values restored even after control edit
        assert_eq!(guard.active_preset(), Some("disabled-preset"));
        assert_eq!(concrete.state().label, "Blocked");
        assert!(concrete.state().disabled);
        // 4. Dark theme preserved
        assert_eq!(guard.presentation().theme, ThemeMode::Dark);
    }

    #[test]
    fn resolve_stage_drag_viewport_snaps_within_12px_and_short_circuits_noops() {
        use storycore::ViewportPreset;

        // Unmoved single click / double-click never mutates viewport.
        assert_eq!(
            workbench::resolve_stage_drag_viewport(640, 1000, false, ViewportPreset::Responsive),
            None
        );
        assert_eq!(
            workbench::resolve_stage_drag_viewport(640, 1000, false, ViewportPreset::Width(640)),
            None
        );

        // Within 12px of right edge snaps to Responsive.
        assert_eq!(
            workbench::resolve_stage_drag_viewport(988, 1000, true, ViewportPreset::Width(640)),
            Some(ViewportPreset::Responsive)
        );
        assert_eq!(
            workbench::resolve_stage_drag_viewport(1000, 1000, true, ViewportPreset::Width(640)),
            Some(ViewportPreset::Responsive)
        );

        // Short-circuit when resolved == start_viewport.
        assert_eq!(
            workbench::resolve_stage_drag_viewport(995, 1000, true, ViewportPreset::Responsive),
            None
        );
        assert_eq!(
            workbench::resolve_stage_drag_viewport(640, 1000, true, ViewportPreset::Width(640)),
            None
        );

        // Outside 12px snap zone commits Width(w).
        assert_eq!(
            workbench::resolve_stage_drag_viewport(987, 1000, true, ViewportPreset::Responsive),
            Some(ViewportPreset::Width(987))
        );
        assert_eq!(
            workbench::resolve_stage_drag_viewport(500, 1000, true, ViewportPreset::Width(640)),
            Some(ViewportPreset::Width(500))
        );
    }

    #[test]
    fn dynamic_panel_clamping_respects_static_bounds_and_body_size_caps() {
        // Static bounds when body_size is None.
        assert_eq!(workbench::clamp_left_width(50.0, None, true, 320), 160);
        assert_eq!(workbench::clamp_left_width(999.0, None, true, 320), 420);
        assert_eq!(workbench::clamp_right_width(50.0, None, true, 224), 240);
        assert_eq!(workbench::clamp_right_width(999.0, None, true, 224), 520);
        assert_eq!(workbench::clamp_bottom_height(50.0, None), 120);
        assert_eq!(workbench::clamp_bottom_height(999.0, None), 520);

        // Dynamic cap preserves >= 240px center width (plus 5px sashes).
        // body_width = 900, right_open = true (320 + 5), left sash = 5 -> max left = 900 - (240 + 5 + 325) = 330.
        assert_eq!(workbench::clamp_left_width(420.0, Some(900), true, 320), 330);
        // When right panel is closed, max left = min(420, 900 - 245) = 420.
        assert_eq!(workbench::clamp_left_width(420.0, Some(900), false, 320), 420);
        // Narrow body_width never panics and floors at min width.
        assert_eq!(workbench::clamp_left_width(420.0, Some(400), true, 320), 160);

        // body_width = 900, left_open = true (224 + 5), right sash = 5 -> max right = 900 - (240 + 5 + 229) = 426.
        assert_eq!(workbench::clamp_right_width(520.0, Some(900), true, 224), 426);
        assert_eq!(workbench::clamp_right_width(520.0, Some(500), true, 224), 240);

        // Dynamic cap preserves >= 160px canvas height (plus 5px horizontal sash).
        // body_height = 500 -> max bottom = 500 - 165 = 335.
        assert_eq!(workbench::clamp_bottom_height(520.0, Some(500)), 335);
        assert_eq!(workbench::clamp_bottom_height(520.0, Some(200)), 120);
    }

    #[test]
    fn viewport_readout_formats_responsive_inside_snap_zone() {
        use storycore::ViewportPreset;

        assert_eq!(
            workbench::format_viewport_readout_with_snap(
                ViewportPreset::Width(640),
                Some(990),
                1000
            ),
            "Responsive"
        );
        assert_eq!(
            workbench::format_viewport_readout_with_snap(
                ViewportPreset::Width(640),
                Some(988),
                1000
            ),
            "Responsive"
        );
        assert_eq!(
            workbench::format_viewport_readout_with_snap(
                ViewportPreset::Width(640),
                Some(987),
                1000
            ),
            "987px"
        );
        assert_eq!(
            workbench::format_viewport_readout_with_snap(ViewportPreset::Responsive, None, 1000),
            "Responsive"
        );
        assert_eq!(
            workbench::format_viewport_readout_with_snap(ViewportPreset::Width(640), None, 1000),
            "640px"
        );
        assert_eq!(
            workbench::format_viewport_readout_with_snap(ViewportPreset::Mobile, None, 1000),
            "390x844"
        );
    }

    #[test]
    fn legacy_panel_styles_preserve_borders_and_plain_controls_header_has_no_underline() {
        for p in [WorkbenchPalette::light(), WorkbenchPalette::dark()] {
            assert!(styles::sidebar_style(p).contains("width: 224px;"));
            assert!(styles::sidebar_style(p).contains("border-right: 1px solid"));
            assert!(!styles::sidebar_style_with_width(p, 280, false).contains("border-right:"));

            assert!(styles::inspector_panel_style(p).contains("width: 320px;"));
            assert!(styles::inspector_panel_style(p).contains("border-left: 1px solid"));
            assert_eq!(
                styles::inspector_container_style(p),
                styles::inspector_panel_style(p)
            );
            assert!(
                !styles::inspector_panel_style_with_width(p, 360, false).contains("border-left:")
            );

            assert!(styles::bottom_panel_style(p).contains("height: 240px;"));
            assert!(styles::bottom_panel_style(p).contains("border-top: 1px solid"));
            assert!(
                !styles::bottom_panel_style_with_height(p, 300, false).contains("border-top:")
            );

            let hdr = styles::inspector_header_title_style(p);
            assert!(!hdr.contains("border-bottom"));
            assert!(hdr.contains("font-weight: 600;"));
        }

        assert!(styles::panel_resize_sash_vertical_style().contains("user-select: none;"));
        assert!(styles::panel_resize_sash_vertical_style().contains("cursor: col-resize;"));
        assert!(styles::panel_resize_sash_horizontal_style().contains("user-select: none;"));
        assert!(styles::panel_resize_sash_horizontal_style().contains("cursor: row-resize;"));
        assert!(styles::stage_resize_handle_style().contains("user-select: none;"));
        assert!(styles::studio_body_style().contains("position: relative;"));
    }

    #[test]
    fn narrow_pane_containment_styles_and_controls_labels_pass_gpu_style_audit() {
        for p in [WorkbenchPalette::light(), WorkbenchPalette::dark()] {
            assert!(styles::sidebar_style(p).contains("overflow-x: hidden; overflow-y: auto;"));
            assert!(
                styles::sidebar_style_with_width(p, 280, false)
                    .contains("overflow-x: hidden; overflow-y: auto;")
            );
            assert!(styles::muted_text_style(p).contains("overflow-wrap: break-word;"));
            assert!(
                styles::code_block_style(p).contains("overflow-x: auto; white-space: pre;")
            );
        }
        assert!(
            styles::inspector_scroll_body_style()
                .contains("overflow-x: hidden; overflow-y: auto;")
        );

        let html = render_workbench_ssr(EmbedMode::Full, InspectorTab::Controls);
        if let Err(errs) = audit_rendered_html(&html) {
            panic!("Narrow-pane containment workbench failed style_audit:\n{errs:#?}\nHTML:\n{html}");
        }

        assert!(html.contains("overflow-x: hidden; overflow-y: auto;"));
        assert!(html.contains("height: 20px; min-width: 0; overflow: hidden;"));
        assert!(html.contains("min-width: 0; overflow: hidden; white-space: nowrap;"));
        assert!(html.contains("justify-content: space-between; gap: 8px; min-width: 0;"));
        assert!(html.contains("overflow-wrap: break-word;"));
        assert!(html.contains("overflow-x: auto; white-space: pre;"));
        assert!(!html.contains("text-overflow"));
    }

    #[test]
    fn mobile_chrome_styles_and_stacking_contexts_pass_gpu_style_audit() {
        for p in [WorkbenchPalette::light(), WorkbenchPalette::dark()] {
            let root = styles::workbench_root_style(p);
            assert!(root.contains("min-height: 0;"), "{root}");
            assert!(!root.contains("min-height: 540px"), "{root}");
            assert!(styles::center_pane_style(p).contains("position: relative;"));
            assert!(styles::center_pane_style(p).contains("z-index: 0;"));
            assert!(styles::icon_button_style(p, false).contains("flex-shrink: 0;"));
            assert!(styles::viewport_readout_style(p).contains("flex-shrink: 0;"));
            assert!(styles::viewport_readout_style(p).contains("white-space: nowrap;"));
            assert!(styles::external_link_button_style(p).contains("flex-shrink: 0;"));
            assert!(styles::external_link_button_style(p).contains("white-space: nowrap;"));

            let style_samples = [
                styles::compact_header_style(p),
                styles::compact_icon_button_style(p, false),
                styles::compact_icon_button_style(p, true),
                String::from(styles::overlay_scrim_style()),
                styles::mobile_nav_drawer_style(p),
                styles::mobile_bottom_sheet_style(p),
                styles::mobile_sheet_header_style(p),
                String::from(styles::mobile_sheet_tablist_style()),
                String::from(styles::mobile_sheet_actions_style()),
                styles::mobile_sheet_tab_style(p, false),
                styles::mobile_sheet_tab_style(p, true),
            ];
            for sample in style_samples {
                for forbidden in [
                    "text-overflow",
                    "vh",
                    "vw",
                    "dvh",
                    "calc(",
                    "min(",
                    "var(",
                    "backdrop-filter",
                    "currentColor",
                ] {
                    assert!(
                        !sample.contains(forbidden),
                        "forbidden token `{forbidden}` in style: {sample}"
                    );
                }
                let html = format!("<div style=\"{sample}\">x</div>");
                if let Err(errs) = audit_rendered_html(&html) {
                    panic!("mobile style helper failed style_audit:\n{errs:#?}\nstyle: {sample}");
                }
            }
        }
        assert!(styles::studio_body_style().contains("position: relative;"));
        assert!(styles::studio_body_style().contains("z-index: 0;"));
    }

    #[test]
    fn mobile_nav_drawer_and_inspector_sheet_render_all_tabs_and_pass_style_audit() {
        use crate::components::mobile_chrome::{
            CompactHeader, MobileInspectorSheet, MobileNavDrawer, MobileOverlayScrim,
        };
        use crate::context::StoryContext;

        #[derive(Props, Clone, PartialEq)]
        struct ChromeProps {
            story: crate::story::ErasedStory,
            palette: WorkbenchPalette,
            tab: InspectorTab,
        }

        fn chrome_harness(props: ChromeProps) -> Element {
            let ctx = use_hook(|| StoryContext::headless(props.story.instantiate()));
            let link_copied = use_signal(|| false);
            rsx! {
                div {
                    CompactHeader {
                        palette: props.palette,
                        show_sidebar_toggle: true,
                        nav_toggle_active: false,
                        breadcrumb_label: String::from("AllKindsWidget"),
                        show_theme_toggle: true,
                        is_dark: props.palette == WorkbenchPalette::dark(),
                        sheet_open: true,
                        on_toggle_nav: move |_| {},
                        on_toggle_theme: move |_| {},
                        on_reset: move |_| {},
                        on_toggle_sheet: move |_| {},
                    }
                    MobileOverlayScrim {
                        on_dismiss: move |_| {},
                    }
                    MobileNavDrawer {
                        palette: props.palette,
                        on_close: move |_| {},
                        div { "Catalog body" }
                    }
                    MobileInspectorSheet {
                        story: props.story,
                        context: ctx,
                        embed: EmbedMode::Full,
                        palette: props.palette,
                        show_debug: false,
                        active_tab: props.tab,
                        link_copied: link_copied,
                        on_select_tab: move |_| {},
                        on_change: move |_| {},
                        on_close: move |_| {},
                    }
                }
            }
        }

        let story = make_all_kinds_story();
        for palette in [WorkbenchPalette::light(), WorkbenchPalette::dark()] {
            for tab in [InspectorTab::Controls, InspectorTab::Code, InspectorTab::Events] {
                let mut vdom = VirtualDom::new_with_props(
                    chrome_harness,
                    ChromeProps {
                        story: story.clone(),
                        palette,
                        tab,
                    },
                );
                vdom.rebuild(&mut NoOpMutations);
                let html = dioxus_ssr::render(&vdom);
                if let Err(errs) = audit_rendered_html(&html) {
                    panic!("mobile chrome ({tab:?}) failed style_audit:\n{errs:#?}\nHTML:\n{html}");
                }
                assert!(html.contains("data-workbench-compact-header=\"true\""));
                assert!(html.contains("data-story-overlay-scrim=\"true\""));
                assert!(html.contains("data-story-mobile-nav=\"open\""));
                assert!(html.contains("data-story-mobile-sheet=\"open\""));
                assert!(html.contains("role=\"dialog\""));
                assert!(html.contains("aria-modal=\"true\""));
                assert!(html.contains("tabindex=\"-1\""));
                assert!(html.contains("role=\"tablist\""));
                assert!(html.contains("Controls (6)"));
                assert!(html.contains(">Code<"));
                assert!(html.contains("Events (0)"));
                assert!(!html.contains("currentColor"));
                match tab {
                    InspectorTab::Controls => assert!(html.contains("role=\"switch\"")),
                    InspectorTab::Code => assert!(html.contains("data-code-copy=\"true\"")),
                    InspectorTab::Events => {
                        assert!(html.contains("aria-label=\"Clear event log\""));
                    }
                }
            }
        }
    }
}
