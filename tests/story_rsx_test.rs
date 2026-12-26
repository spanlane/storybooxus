use dioxus::prelude::*;
use storybooxus::storycore::{StoryChoice, StoryControls, StoryEntryMeta};
use storybooxus::{StoryContext, StoryView, TypedStory, story_rsx};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
#[story(crate = "::storybooxus::storycore")]
enum SideChoice {
    #[default]
    Bottom,
    Top,
}

#[derive(Debug, Clone, PartialEq, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
struct DemoState {
    #[story(control(label = "Label", binding = "children", library_value = "Continue"))]
    label: String,
    #[story(control(label = "Placeholder", library_value = "Pick one"))]
    placeholder: String,
    #[story(control(label = "Disabled", library_value = false))]
    disabled: bool,
    #[story(control(label = "Offset", library_value = 4.0))]
    offset: f32,
    #[story(control(label = "Invalid", library_value = false))]
    invalid: bool,
    #[story(control(label = "Side", library_value = SideChoice::Bottom))]
    side: SideChoice,
    #[story(control(label = "Pending", library_value = false))]
    pending: bool,
    pub clicks: u32,
}

impl Default for DemoState {
    fn default() -> Self {
        Self {
            label: String::from("Continue"),
            placeholder: String::from("Pick one"),
            disabled: false,
            offset: 4.0,
            invalid: false,
            side: SideChoice::Bottom,
            pending: false,
            clicks: 0,
        }
    }
}

const ITEMS: &[(&str, &str, bool)] = &[("a", "Alpha", false), ("b", "Beta", true)];
const DEMO_HREF: &str = "https://example.com";

#[component]
fn LoaderIcon(#[props(extends = GlobalAttributes)] attributes: Vec<Attribute>) -> Element {
    rsx! {
        span { ..attributes, "spinner" }
    }
}

#[component]
fn FakeButton(
    #[props(default)] disabled: bool,
    #[props(default)] offset: f32,
    #[props(default)] invalid: Option<bool>,
    #[props(default)] side: Option<&'static str>,
    #[props(default)] href: Option<&'static str>,
    #[props(default)] placeholder: Option<String>,
    #[props(default)] on_press: Option<EventHandler<()>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let _ = (offset, invalid, side, href, on_press);
    rsx! {
        button {
            disabled,
            "data-placeholder": placeholder.unwrap_or_default(),
            ..attributes,
            {children}
        }
    }
}

fn demo_view() -> StoryView<DemoState> {
    story_rsx! {
        state: |state: &DemoState, ctx|
        imports: [
            "use demo::FakeButton;",
            "use demo::LoaderIcon;",
            "use demo::UnusedOnly;",
        ],
        setup: {
            let placeholder = state.placeholder.clone();
            let show_spinner = state.pending;
        },
        stage_setup: {
            let ctx_press = ctx.clone();
        },
        rsx: {
            #[story(unwrap)]
            div {
                class: "stage-wrapper",
                FakeButton {
                    #[story(default = false)]
                    disabled: state.disabled,
                    #[story(default = 4.0)]
                    offset: state.offset,
                    #[story(default = Some(false))]
                    invalid: Some(state.invalid),
                    #[story(
                        default_if = state.side == SideChoice::Bottom,
                        code = format!("Some(\"{}\")", state.side.rsx_variant())
                    )]
                    side: Some(state.side.rsx_variant()),
                    #[story(eval)]
                    href: DEMO_HREF,
                    placeholder: "{placeholder}",
                    class: "btn-primary",
                    style: "color: red;",
                    #[story(stage)]
                    on_press: move |_| {
                        ctx_press.update_state(|s, _| s.clicks += 1);
                    },
                    if show_spinner {
                        LoaderIcon { class: "spin", "aria-hidden": "true" }
                    }
                    "{state.label}"
                }
                #[story(stage)]
                span { class: "sr-only", "Stage readout" }
                ul {
                    class: "list",
                    #[story(unroll)]
                    for (val, text, item_disabled) in ITEMS {
                        li {
                            key: "{val}",
                            #[story(eval)]
                            "data-val": *val,
                            #[story(default = false)]
                            "data-disabled": *item_disabled,
                            class: "item",
                            "{text}"
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn story_rsx_dual_expands_live_ssr_and_clean_headless_codegen() {
    let view = demo_view();
    let story = TypedStory::from_view(
        StoryEntryMeta {
            slug: "demo-btn",
            title: "Default",
            category: "Components",
            description: "Demo",
            component_name: "FakeButton",
            source_file: file!(),
            source_line: line!(),
            substories: &[],
        },
        DemoState::default(),
        view.clone(),
    )
    .erase();

    // 1. Live SSR renders Tailwind class, stage-only readout, and dynamic values.
    let ctx = StoryContext::headless(story.instantiate());
    #[derive(Clone, PartialEq, Props)]
    struct Harness {
        ctx: StoryContext,
    }
    let mut vdom = VirtualDom::new_with_props(|p: Harness| p.ctx.render(), Harness { ctx });
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("stage-wrapper"), "{html}");
    assert!(html.contains("btn-primary"), "{html}");
    assert!(html.contains("Stage readout"), "{html}");
    assert!(html.contains("Alpha"), "{html}");
    assert!(html.contains("Beta"), "{html}");

    // 2. Default state codegen elides defaults, strips class/style/key/stage, keeps aria-hidden & eval props.
    let default_code = view.render_codegen(&DemoState::default(), false);
    assert!(default_code.contains("use demo::FakeButton;\n"), "{default_code}");
    assert!(!default_code.contains("LoaderIcon"), "{default_code}");
    assert!(!default_code.contains("UnusedOnly"), "{default_code}");
    assert!(!default_code.contains("class:"), "{default_code}");
    assert!(!default_code.contains("style:"), "{default_code}");
    assert!(!default_code.contains("key:"), "{default_code}");
    assert!(!default_code.contains("on_press:"), "{default_code}");
    assert!(!default_code.contains("stage-wrapper"), "{default_code}");
    assert!(!default_code.contains("Stage readout"), "{default_code}");
    assert!(default_code.contains("href: \"https://example.com\","), "{default_code}");
    assert!(default_code.contains("placeholder: \"Pick one\","), "{default_code}");
    assert!(!default_code.contains("disabled:"), "{default_code}");
    assert!(!default_code.contains("offset:"), "{default_code}");
    assert!(!default_code.contains("invalid:"), "{default_code}");
    assert!(!default_code.contains("side:"), "{default_code}");
    assert!(default_code.contains("\"data-val\": \"a\","), "{default_code}");
    assert!(default_code.contains("\"data-val\": \"b\","), "{default_code}");
    assert!(default_code.contains("\"data-disabled\": true,"), "{default_code}");
    assert!(!default_code.contains("\"data-disabled\": false,"), "{default_code}");

    // 3. String-literal import guard: typing "LoaderIcon" into Label must NOT add `use demo::LoaderIcon;`.
    let literal_trap = view.render_codegen(
        &DemoState {
            label: String::from("LoaderIcon"),
            pending: false,
            ..DemoState::default()
        },
        false,
    );
    assert!(!literal_trap.contains("use demo::LoaderIcon;"), "{literal_trap}");
    assert!(literal_trap.contains("\"LoaderIcon\""), "{literal_trap}");

    // 4. Non-default state emits all changed props, f32 decimal, and conditional LoaderIcon import + aria-hidden.
    let changed = view.render_codegen(
        &DemoState {
            disabled: true,
            offset: 8.0,
            invalid: true,
            side: SideChoice::Top,
            pending: true,
            ..DemoState::default()
        },
        false,
    );
    assert!(changed.contains("use demo::LoaderIcon;\n"), "{changed}");
    assert!(changed.contains("disabled: true,"), "{changed}");
    assert!(changed.contains("offset: 8.0,"), "{changed}");
    assert!(changed.contains("invalid: Some(true),"), "{changed}");
    assert!(changed.contains("side: Some(\"Top\"),"), "{changed}");
    assert!(changed.contains("\"aria-hidden\": \"true\","), "{changed}");

    // 5. include_defaults = true emits all default props.
    let full = view.render_codegen(&DemoState::default(), true);
    assert!(full.contains("disabled: false,"), "{full}");
    assert!(full.contains("offset: 4.0,"), "{full}");
    assert!(full.contains("invalid: Some(false),"), "{full}");
    assert!(full.contains("side: Some(\"Bottom\"),"), "{full}");
}

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
struct PreambleState {
    #[story(control(label = "Disabled", library_value = false))]
    disabled: bool,
}

#[test]
fn story_rsx_preserves_preamble_symbolic_locals_in_text_and_props() {
    let view: StoryView<PreambleState> = story_rsx! {
        state: |state: &PreambleState, _ctx|
        imports: [
            "use demo::use_title;",
        ],
        preamble: {
            let active_title = use_title();
        },
        rsx: {
            div {
                "data-title": "{active_title}",
                #[story(default = false)]
                "data-disabled": state.disabled,
                "{active_title}"
                "{active_title.len()}"
            }
        }
    };

    fn use_title() -> String {
        String::from("Profile")
    }

    let code = view.render_codegen(&PreambleState::default(), false);
    assert!(code.contains("use demo::use_title;\n"), "{code}");
    assert!(code.contains("let active_title = use_title();\n\nrsx! {"), "{code}");
    assert!(code.contains("\"data-title\": \"{active_title}\","), "{code}");
    assert!(code.contains("\"{active_title}\""), "{code}");
    assert!(code.contains("\"{active_title.len()}\""), "{code}");
    assert!(!code.contains("data-disabled"), "{code}");
}

const BUTTON_CLASS: &str = "px-4 py-2 rounded-md bg-zinc-900 text-white";
const PANEL_STYLE: &str = "min-width: 240px; padding: 12px;";

fn styled_view() -> StoryView<DemoState> {
    story_rsx! {
        state: |state: &DemoState, ctx|
        imports: [
            "use demo::FakeButton;",
        ],
        setup: {
            let viewport_class = format!(
                "drawer-viewport drawer-side-{}",
                state.side.rsx_variant().to_ascii_lowercase()
            );
            let dynamic_style = format!("gap: {}px;", state.offset as i32);
        },
        stage_setup: {
            let ctx_press = ctx.clone();
        },
        rsx: {
            #[story(unwrap)]
            div {
                class: "stage-wrapper-unwrapped",
                style: "background: hotpink;",
                div {
                    class: viewport_class,
                    style: dynamic_style,
                    FakeButton {
                        class: BUTTON_CLASS,
                        style: PANEL_STYLE,
                        #[story(default = false)]
                        disabled: state.disabled,
                        #[story(stage)]
                        on_press: move |_| {
                            ctx_press.update_state(|s, _| s.clicks += 1);
                        },
                        "{state.label}"
                    }
                    span {
                        class: "literal-class",
                        #[story(stage)]
                        style: "outline: 1px dashed red;",
                        "Badge"
                    }
                    #[story(stage)]
                    span {
                        class: "stage-only-element-class",
                        "Stage readout"
                    }
                    ul {
                        #[story(unroll)]
                        for (val, text, _item_disabled) in ITEMS {
                            li {
                                key: "{val}",
                                class: "item-row-{val}",
                                "{text}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn story_rsx_styled_codegen_resolves_styles_and_preserves_strip_invariants() {
    let view = styled_view();
    let state = DemoState::default();

    // Headless codegen strips class, style, key, #[story(stage)], and unwraps #[story(unwrap)].
    let headless = view.render_codegen(&state, false);
    assert!(!headless.contains("class:"), "{headless}");
    assert!(!headless.contains("style:"), "{headless}");
    assert!(!headless.contains("key:"), "{headless}");
    assert!(!headless.contains("on_press:"), "{headless}");
    assert!(!headless.contains("stage-wrapper-unwrapped"), "{headless}");
    assert!(!headless.contains("Stage readout"), "{headless}");
    assert!(!headless.contains("BUTTON_CLASS"), "{headless}");
    assert!(!headless.contains("viewport_class"), "{headless}");
    assert!(headless.contains("FakeButton {"), "{headless}");

    // Styled codegen resolves LitStr, const &str ident, and setup: String locals to literal strings.
    let styled = view.render_styled_codegen(&state, false);
    assert!(
        styled.contains("class: \"drawer-viewport drawer-side-bottom\","),
        "{styled}"
    );
    assert!(styled.contains("style: \"gap: 4px;\","), "{styled}");
    assert!(
        styled.contains("class: \"px-4 py-2 rounded-md bg-zinc-900 text-white\","),
        "{styled}"
    );
    assert!(
        styled.contains("style: \"min-width: 240px; padding: 12px;\","),
        "{styled}"
    );
    assert!(styled.contains("class: \"literal-class\","), "{styled}");
    assert!(styled.contains("class: \"item-row-a\","), "{styled}");
    assert!(styled.contains("class: \"item-row-b\","), "{styled}");

    // Never emit raw const or setup local identifiers for class/style.
    assert!(!styled.contains("BUTTON_CLASS"), "{styled}");
    assert!(!styled.contains("PANEL_STYLE"), "{styled}");
    assert!(!styled.contains("viewport_class"), "{styled}");
    assert!(!styled.contains("dynamic_style"), "{styled}");

    // Still strips key, #[story(stage)] props/elements, and unwraps #[story(unwrap)].
    assert!(!styled.contains("key:"), "{styled}");
    assert!(!styled.contains("on_press:"), "{styled}");
    assert!(!styled.contains("outline: 1px dashed red;"), "{styled}");
    assert!(!styled.contains("stage-only-element-class"), "{styled}");
    assert!(!styled.contains("Stage readout"), "{styled}");
    assert!(!styled.contains("stage-wrapper-unwrapped"), "{styled}");
    assert!(!styled.contains("hotpink"), "{styled}");

    // Dynamic state update reflects in styled codegen.
    let top_state = DemoState {
        side: SideChoice::Top,
        offset: 12.0,
        ..DemoState::default()
    };
    let styled_top = view.render_styled_codegen(&top_state, false);
    assert!(
        styled_top.contains("class: \"drawer-viewport drawer-side-top\","),
        "{styled_top}"
    );
    assert!(styled_top.contains("style: \"gap: 12px;\","), "{styled_top}");
}

#[test]
fn code_panel_defaults_to_headless_and_toggles_to_styled_rsx() {
    use std::any::Any;
    use std::rc::Rc;

    use dioxus::core::{
        BorrowedAttributeValue, ElementId, Event, NoOpMutations, WriteMutations,
    };
    use dioxus::html::geometry::{
        ClientPoint, Coordinates, ElementPoint, PagePoint, ScreenPoint,
    };
    use dioxus::html::input_data::{MouseButton, MouseButtonSet};
    use dioxus::html::{
        AnimationData, BeforeInputData, CancelData, ClipboardData, CompositionData, DragData,
        FocusData, FormData, HasMouseData, HtmlEventConverter, ImageData,
        InteractionElementOffset, InteractionLocation, KeyboardData, MediaData,
        ModifiersInteraction, MountedData, MouseData, PlatformEventData, PointerData,
        PointerInteraction, ResizeData, ScrollData, SelectionData, ToggleData, TouchData,
        TransitionData, VisibleData, WheelData, set_event_converter,
    };
    use storybooxus::storycore::EmbedMode;
    use storybooxus::{CodePanel, ErasedStory, WorkbenchPalette};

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

    struct TestConverter;
    impl HtmlEventConverter for TestConverter {
        fn convert_animation_data(&self, _: &PlatformEventData) -> AnimationData { unimplemented!() }
        fn convert_before_input_data(&self, _: &PlatformEventData) -> BeforeInputData { unimplemented!() }
        fn convert_cancel_data(&self, _: &PlatformEventData) -> CancelData { unimplemented!() }
        fn convert_clipboard_data(&self, _: &PlatformEventData) -> ClipboardData { unimplemented!() }
        fn convert_composition_data(&self, _: &PlatformEventData) -> CompositionData { unimplemented!() }
        fn convert_drag_data(&self, _: &PlatformEventData) -> DragData { unimplemented!() }
        fn convert_focus_data(&self, _: &PlatformEventData) -> FocusData { unimplemented!() }
        fn convert_form_data(&self, _: &PlatformEventData) -> FormData { unimplemented!() }
        fn convert_image_data(&self, _: &PlatformEventData) -> ImageData { unimplemented!() }
        fn convert_keyboard_data(&self, _: &PlatformEventData) -> KeyboardData { unimplemented!() }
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

    set_event_converter(Box::new(TestConverter));

    struct ToggleIdCollector {
        stack: Vec<(Option<ElementId>, bool)>,
        toggle_id: Option<ElementId>,
    }

    impl ToggleIdCollector {
        fn record_if_matched(&mut self) {
            if let Some(&(Some(id), true)) = self.stack.last() {
                self.toggle_id = Some(id);
            }
        }
    }

    impl WriteMutations for ToggleIdCollector {
        fn push_id(&mut self, id: ElementId) {
            self.stack.push((Some(id), false));
        }
        fn child(&mut self, _idx: usize) {
            self.stack.push((None, false));
        }
        fn pop(&mut self) {
            self.stack.pop();
        }
        fn create_element(&mut self, _tag: &str, _ns: Option<&str>) {
            self.stack.push((None, false));
        }
        fn create_text(&mut self, _value: &str) {
            self.stack.push((None, false));
        }
        fn clone(&mut self) {
            let top = self.stack.last().copied().unwrap_or((None, false));
            self.stack.push(top);
        }
        fn append_children(&mut self, m: usize) {
            let new_len = self.stack.len().saturating_sub(m);
            self.stack.truncate(new_len);
        }
        fn replace_with(&mut self, m: usize) {
            let new_len = self.stack.len().saturating_sub(m);
            self.stack.truncate(new_len);
        }
        fn insert_after(&mut self, m: usize) {
            let new_len = self.stack.len().saturating_sub(m);
            self.stack.truncate(new_len);
        }
        fn insert_before(&mut self, m: usize) {
            let new_len = self.stack.len().saturating_sub(m);
            self.stack.truncate(new_len);
        }
        fn set_attribute(
            &mut self,
            name: &str,
            _ns: Option<&str>,
            value: BorrowedAttributeValue<'_>,
        ) {
            if name == "aria-checked"
                && matches!(value, BorrowedAttributeValue::Text("false"))
            {
                if let Some(top) = self.stack.last_mut() {
                    top.1 = true;
                }
                self.record_if_matched();
            }
        }
        fn set_text(&mut self, _value: &str) {}
        fn add_event_listener(&mut self, _name: &str) {}
        fn remove_event_listener(&mut self, _name: &str) {}
        fn remove(&mut self) {}
        fn set_id(&mut self, id: ElementId) {
            if let Some(top) = self.stack.last_mut() {
                top.0 = Some(id);
            }
            self.record_if_matched();
        }
    }

    let story = TypedStory::from_view(
        StoryEntryMeta {
            slug: "styled-code-panel",
            title: "Styled Code Panel",
            category: "Components",
            description: "CodePanel toggle test",
            component_name: "FakeButton",
            source_file: file!(),
            source_line: line!(),
            substories: &[],
        },
        DemoState::default(),
        styled_view(),
    )
    .erase();
    let ctx = StoryContext::headless(story.instantiate());

    #[derive(Clone, PartialEq, Props)]
    struct PanelHarness {
        story: ErasedStory,
        context: StoryContext,
    }

    let mut vdom = VirtualDom::new_with_props(
        |p: PanelHarness| {
            rsx! {
                CodePanel {
                    story: p.story,
                    context: p.context,
                    embed: EmbedMode::Preview,
                    palette: WorkbenchPalette::light(),
                }
            }
        },
        PanelHarness {
            story,
            context: ctx,
        },
    );

    let mut collector = ToggleIdCollector {
        stack: Vec::new(),
        toggle_id: None,
    };
    vdom.rebuild(&mut collector);
    let toggle_id = collector
        .toggle_id
        .expect("Styled toggle button with data-code-styled-toggle=\"true\" must mount");

    // Default state: styled = false (Headless RSX).
    let html_default = dioxus_ssr::render(&vdom);
    assert!(
        html_default.contains("data-code-styled-toggle=\"true\""),
        "{html_default}"
    );
    assert!(
        html_default.contains("role=\"switch\""),
        "{html_default}"
    );
    assert!(
        html_default.contains("aria-checked=\"false\""),
        "{html_default}"
    );
    assert!(!html_default.contains("drawer-viewport"), "{html_default}");
    assert!(!html_default.contains("px-4 py-2"), "{html_default}");
    assert!(html_default.contains("FakeButton"), "{html_default}");

    // Click Styled toggle -> styled = true (Styled RSX).
    let click_event = Event::new(
        Rc::new(PlatformEventData::new(Box::new(()))) as Rc<dyn Any>,
        true,
    );
    vdom.runtime()
        .handle_event("click", click_event, toggle_id);
    vdom.render_immediate(&mut NoOpMutations);

    let html_styled = dioxus_ssr::render(&vdom);
    assert!(
        html_styled.contains("aria-checked=\"true\""),
        "{html_styled}"
    );
    assert!(
        html_styled.contains("drawer-viewport drawer-side-bottom"),
        "{html_styled}"
    );
    assert!(
        html_styled.contains("px-4 py-2 rounded-md bg-zinc-900 text-white"),
        "{html_styled}"
    );
    assert!(
        html_styled.contains("min-width: 240px; padding: 12px;"),
        "{html_styled}"
    );
    assert!(!html_styled.contains("BUTTON_CLASS"), "{html_styled}");
}

const PRESERVED_ITEM_CLASS: &str = "px-2 py-1 text-sm";

#[test]
fn story_rsx_preserves_for_loops_by_default_in_headless_and_styled_codegen() {
    let view: StoryView<PreambleState> = story_rsx! {
        state: |_state: &PreambleState, _ctx|
        imports: [
            "use demo::FakeButton;",
            "use demo::UnusedOnly;",
        ],
        preamble: {
            const FRUITS: &[(&str, &str, &str)] = &[
                ("apple", "Apple", "row-apple"),
                ("pear", "Pear", "row-pear"),
            ];
        },
        rsx: {
            div {
                ul {
                    for idx in 1..=3 {
                        li {
                            key: "{idx}",
                            class: PRESERVED_ITEM_CLASS,
                            "{idx}"
                        }
                    }
                }
                ul {
                    for (value, label, row_class) in FRUITS {
                        li {
                            key: "{value}",
                            "data-value": *value,
                            class: *row_class,
                            FakeButton {
                                class: "item-row-{value}",
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    };

    // 1. Live SSR still executes both loops at runtime.
    let story = TypedStory::from_view(
        StoryEntryMeta {
            slug: "preserved-for",
            title: "Preserved For",
            category: "Components",
            description: "Preserved for-loop codegen test",
            component_name: "FakeButton",
            source_file: file!(),
            source_line: line!(),
            substories: &[],
        },
        PreambleState::default(),
        view.clone(),
    )
    .erase();
    let ctx = StoryContext::headless(story.instantiate());
    #[derive(Clone, PartialEq, Props)]
    struct Harness {
        ctx: StoryContext,
    }
    let mut vdom = VirtualDom::new_with_props(|p: Harness| p.ctx.render(), Harness { ctx });
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Apple"), "{html}");
    assert!(html.contains("Pear"), "{html}");
    assert!(html.contains("row-apple"), "{html}");
    assert!(html.contains(">1<"), "{html}");
    assert!(html.contains(">3<"), "{html}");

    // 2. Headless codegen preserves both `for` loops, emits `const FRUITS`, keeps `FakeButton`,
    //    drops `UnusedOnly`, and strips `class:` and `key:`.
    let headless = view.render_codegen(&PreambleState::default(), false);
    assert!(headless.contains("use demo::FakeButton;\n"), "{headless}");
    assert!(!headless.contains("UnusedOnly"), "{headless}");
    assert!(headless.contains("const FRUITS:"), "{headless}");
    assert!(headless.contains("for idx in 1..=3 {"), "{headless}");
    assert!(headless.contains("\"{idx}\""), "{headless}");
    assert!(
        headless.contains("for (value, label, row_class) in FRUITS {"),
        "{headless}"
    );
    assert!(headless.contains("\"data-value\": *value,"), "{headless}");
    assert!(headless.contains("\"{label}\""), "{headless}");
    assert!(!headless.contains("key:"), "{headless}");
    assert!(!headless.contains("class:"), "{headless}");
    assert!(!headless.contains("PRESERVED_ITEM_CLASS"), "{headless}");

    // 3. Styled codegen resolves module const `PRESERVED_ITEM_CLASS` to a string literal inside
    //    the preserved loop, keeps symbolic `class: *row_class` and `"item-row-{value}"` verbatim,
    //    and still strips `key:`.
    let styled = view.render_styled_codegen(&PreambleState::default(), false);
    assert!(styled.contains("for idx in 1..=3 {"), "{styled}");
    assert!(
        styled.contains("class: \"px-2 py-1 text-sm\","),
        "{styled}"
    );
    assert!(!styled.contains("PRESERVED_ITEM_CLASS"), "{styled}");
    assert!(
        styled.contains("for (value, label, row_class) in FRUITS {"),
        "{styled}"
    );
    assert!(styled.contains("class: *row_class,"), "{styled}");
    assert!(styled.contains("class: \"item-row-{value}\","), "{styled}");
    assert!(!styled.contains("key:"), "{styled}");
}
