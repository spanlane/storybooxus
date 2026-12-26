#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use storybooxus::components::workbench::{
    apply_sidebar_filter_input, group_stories_by_component, is_sidebar_group_open,
    toggle_sidebar_group,
};
use storybooxus::storycore::{EmbedMode, StoryControls, StoryEntryMeta, audit_rendered_html};
use storybooxus::{ErasedStory, StoryCatalog, StoryWorkbench, TypedStory};

#[derive(Debug, Clone, PartialEq, Default, StoryControls)]
#[story(crate = "::storybooxus::storycore")]
struct DummyState {}

fn make_story(slug: &'static str, title: &'static str, component_name: &'static str) -> ErasedStory {
    TypedStory::new(
        StoryEntryMeta {
            slug,
            title,
            category: "Primitives",
            description: "Sidebar filter collapse test story",
            component_name,
            source_file: "tests/sidebar_filter_collapse_test.rs",
            source_line: 1,
            substories: &[],
        },
        DummyState::default(),
        move |_state, _ctx| rsx! { div { "{title}" } },
    )
    .erase()
}

fn sample_catalog() -> StoryCatalog {
    StoryCatalog::new()
        .with_story(make_story("button", "Default", "Button"))
        .with_story(make_story("button-link", "As Link", "Button"))
        .with_story(make_story("select", "Default", "Select"))
        .with_story(make_story("select-grouped", "Grouped", "Select"))
}

#[test]
fn filtering_auto_expands_previously_collapsed_matching_groups() {
    let mut collapsed = BTreeSet::from([String::from("Button")]);
    let mut filter_collapsed = BTreeSet::new();

    // Unfiltered: Button is collapsed, Select is open.
    assert!(!is_sidebar_group_open("", "Button", &collapsed, &filter_collapsed));
    assert!(is_sidebar_group_open("", "Select", &collapsed, &filter_collapsed));

    // Typing a filter auto-expands matching Button without mutating persistent collapsed_groups.
    apply_sidebar_filter_input("", "btn", &mut filter_collapsed);
    assert!(is_sidebar_group_open("btn", "Button", &collapsed, &filter_collapsed));
    assert!(collapsed.contains("Button"));

    // Unfiltered toggle still operates on persistent collapsed_groups.
    toggle_sidebar_group(false, "Select", &mut collapsed, &mut filter_collapsed);
    assert!(collapsed.contains("Select"));
    assert!(filter_collapsed.is_empty());
}

#[test]
fn toggling_group_while_filtered_collapses_only_filter_state() {
    let mut collapsed = BTreeSet::from([String::from("Select")]);
    let mut filter_collapsed = BTreeSet::new();

    // While filtered, Button starts expanded.
    assert!(is_sidebar_group_open("button", "Button", &collapsed, &filter_collapsed));

    // Clicking Button header while filtered collapses Button in filter_collapsed only.
    toggle_sidebar_group(true, "Button", &mut collapsed, &mut filter_collapsed);
    assert!(!is_sidebar_group_open("button", "Button", &collapsed, &filter_collapsed));
    assert!(filter_collapsed.contains("Button"));
    assert!(!collapsed.contains("Button"));
    assert!(collapsed.contains("Select"));

    // Clicking Button header again while filtered re-expands Button.
    toggle_sidebar_group(true, "Button", &mut collapsed, &mut filter_collapsed);
    assert!(is_sidebar_group_open("button", "Button", &collapsed, &filter_collapsed));
    assert!(!filter_collapsed.contains("Button"));
    assert!(!collapsed.contains("Button"));
}

#[test]
fn whitespace_and_case_only_edits_preserve_filter_collapsed_groups() {
    let collapsed = BTreeSet::new();
    let mut filter_collapsed = BTreeSet::from([String::from("Button")]);

    // Trailing/leading whitespace or case change with identical normalized needle does NOT reset.
    apply_sidebar_filter_input("button", "  Button  ", &mut filter_collapsed);
    assert!(filter_collapsed.contains("Button"));
    assert!(!is_sidebar_group_open("button", "Button", &collapsed, &filter_collapsed));

    apply_sidebar_filter_input("  Button  ", "BUTTON", &mut filter_collapsed);
    assert!(filter_collapsed.contains("Button"));
    assert!(!is_sidebar_group_open("button", "Button", &collapsed, &filter_collapsed));
}

#[test]
fn changing_normalized_needle_clears_filter_collapsed_groups_and_reexpands() {
    let collapsed = BTreeSet::from([String::from("Button")]);
    let mut filter_collapsed = BTreeSet::from([String::from("Button")]);

    assert!(!is_sidebar_group_open("but", "Button", &collapsed, &filter_collapsed));

    // Changing normalized needle clears filter_collapsed_groups -> matching groups auto-expand.
    apply_sidebar_filter_input("but", "butt", &mut filter_collapsed);
    assert!(filter_collapsed.is_empty());
    assert!(is_sidebar_group_open("butt", "Button", &collapsed, &filter_collapsed));
    assert!(collapsed.contains("Button"));
}

#[test]
fn clearing_search_restores_pre_filter_collapsed_groups_verbatim() {
    let mut collapsed = BTreeSet::from([String::from("Select")]);
    let mut filter_collapsed = BTreeSet::new();

    // Filter to "button" and collapse Button while filtered.
    apply_sidebar_filter_input("", "button", &mut filter_collapsed);
    toggle_sidebar_group(true, "Button", &mut collapsed, &mut filter_collapsed);
    assert!(!is_sidebar_group_open("button", "Button", &collapsed, &filter_collapsed));

    // Clear search (even via whitespace-only string): filter_collapsed clears and
    // pre-filter collapsed_groups is restored verbatim (Select closed, Button open).
    apply_sidebar_filter_input("button", "   ", &mut filter_collapsed);
    assert!(filter_collapsed.is_empty());
    assert!(is_sidebar_group_open("", "Button", &collapsed, &filter_collapsed));
    assert!(!is_sidebar_group_open("", "Select", &collapsed, &filter_collapsed));
}

#[test]
fn workbench_ssr_renders_sidebar_aria_expanded_and_story_links_matching_helpers() {
    #[derive(Props, Clone, PartialEq)]
    struct WorkbenchHarnessProps {
        catalog: StoryCatalog,
    }

    fn workbench_harness(props: WorkbenchHarnessProps) -> Element {
        rsx! {
            StoryWorkbench {
                catalog: props.catalog,
                embed: Some(EmbedMode::Full),
            }
        }
    }

    let catalog = sample_catalog();
    let mut vdom = VirtualDom::new_with_props(
        workbench_harness,
        WorkbenchHarnessProps {
            catalog: catalog.clone(),
        },
    );
    vdom.rebuild(&mut NoOpMutations);
    let html = dioxus_ssr::render(&vdom);

    assert!(audit_rendered_html(&html).is_ok(), "SSR HTML failed style audit:\n{html}");
    assert!(html.contains("data-sidebar-component=\"Button\""), "{html}");
    assert!(html.contains("data-sidebar-component=\"Select\""), "{html}");
    assert_eq!(html.matches("aria-expanded=\"true\"").count(), 2, "{html}");
    assert_eq!(html.matches("aria-expanded=\"false\"").count(), 0, "{html}");
    assert!(html.contains("data-sidebar-story-slug=\"button\""), "{html}");
    assert!(html.contains("data-sidebar-story-slug=\"button-link\""), "{html}");
    assert!(html.contains("data-sidebar-story-slug=\"select\""), "{html}");
    assert!(html.contains("data-sidebar-story-slug=\"select-grouped\""), "{html}");

    // Render-level verification of filtered group collapse rendering contract using the
    // exact same pure helpers (`group_stories_by_component` + `is_sidebar_group_open`).
    #[derive(Props, Clone, PartialEq)]
    struct FilteredSidebarProps {
        catalog: StoryCatalog,
        filter_needle: String,
        collapsed: BTreeSet<String>,
        filter_collapsed: BTreeSet<String>,
    }

    fn filtered_sidebar_harness(props: FilteredSidebarProps) -> Element {
        let groups = group_stories_by_component(&props.catalog, &props.filter_needle);
        rsx! {
            div {
                for (comp_name, entries) in groups {
                    {
                        let is_open = is_sidebar_group_open(
                            &props.filter_needle,
                            &comp_name,
                            &props.collapsed,
                            &props.filter_collapsed,
                        );
                        let chevron_style = if is_open {
                            "display: flex;"
                        } else {
                            "display: flex; transform: rotate(-90deg);"
                        };
                        rsx! {
                            div {
                                button {
                                    r#type: "button",
                                    aria_expanded: if is_open { "true" } else { "false" },
                                    "data-sidebar-component": "{comp_name}",
                                    span { style: "{chevron_style}", "{comp_name}" }
                                }
                                if is_open {
                                    div {
                                        for entry in entries {
                                            button {
                                                r#type: "button",
                                                "data-sidebar-story-slug": "{entry.slug()}",
                                                "{entry.meta().title}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let render_sidebar = |needle: &str, collapsed: &BTreeSet<String>, filter_collapsed: &BTreeSet<String>| {
        let mut vdom = VirtualDom::new_with_props(
            filtered_sidebar_harness,
            FilteredSidebarProps {
                catalog: catalog.clone(),
                filter_needle: String::from(needle),
                collapsed: collapsed.clone(),
                filter_collapsed: filter_collapsed.clone(),
            },
        );
        vdom.rebuild(&mut NoOpMutations);
        dioxus_ssr::render(&vdom)
    };

    let mut collapsed = BTreeSet::from([String::from("Button")]);
    let mut filter_collapsed = BTreeSet::new();

    // Filtered "button": Button auto-expands with aria-expanded="true" and both story links.
    let expanded_html = render_sidebar("button", &collapsed, &filter_collapsed);
    assert!(expanded_html.contains("aria-expanded=\"true\""), "{expanded_html}");
    assert!(!expanded_html.contains("rotate(-90deg)"), "{expanded_html}");
    assert!(expanded_html.contains("data-sidebar-story-slug=\"button\""), "{expanded_html}");
    assert!(expanded_html.contains("data-sidebar-story-slug=\"button-link\""), "{expanded_html}");

    // Toggle Button while filtered -> aria-expanded="false", rotated chevron, story links hidden.
    toggle_sidebar_group(true, "Button", &mut collapsed, &mut filter_collapsed);
    let collapsed_html = render_sidebar("button", &collapsed, &filter_collapsed);
    assert!(collapsed_html.contains("aria-expanded=\"false\""), "{collapsed_html}");
    assert!(collapsed_html.contains("rotate(-90deg)"), "{collapsed_html}");
    assert!(!collapsed_html.contains("data-sidebar-story-slug=\"button\""), "{collapsed_html}");
    assert!(!collapsed_html.contains("data-sidebar-story-slug=\"button-link\""), "{collapsed_html}");
}
