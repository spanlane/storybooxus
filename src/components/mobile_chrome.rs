//! Compact mobile workbench chrome: 44px header, overlay scrim, catalog drawer, and inspector sheet.
//!
//! All elements and inline styles strictly obey `storycore::style_audit` rules for cross-host
//! parity across Web DOM, Blitz Native, and GPU `UiSubtreeHost`.

use dioxus::prelude::*;
use storycore::EmbedMode;

use crate::components::code_panel::CodePanel;
use crate::components::controls_panel::ControlsPanel;
use crate::components::event_log_panel::EventLogPanel;
use crate::components::icons::{
    CloseIcon, InspectorIcon, MoonIcon, ResetIcon, SidebarIcon, StorybooxusIcon, SunIcon,
};
use crate::components::is_button_activation_key;
use crate::components::styles::{
    WorkbenchPalette, compact_header_style, compact_icon_button_style, inspector_scroll_body_style,
    mobile_bottom_sheet_style, mobile_nav_drawer_style, mobile_sheet_actions_style,
    mobile_sheet_header_style, mobile_sheet_tab_style, mobile_sheet_tablist_style,
    overlay_scrim_style,
};
use crate::components::workbench::{InspectorTab, copy_link_button};
use crate::context::StoryContext;
use crate::story::ErasedStory;

/// Compact `44px` mobile top bar rendered in [`storycore::WorkbenchLayoutMode::Compact`].
#[component]
pub(crate) fn CompactHeader(
    palette: WorkbenchPalette,
    show_sidebar_toggle: bool,
    nav_toggle_active: bool,
    breadcrumb_label: String,
    show_theme_toggle: bool,
    is_dark: bool,
    sheet_open: bool,
    on_toggle_nav: EventHandler<()>,
    on_toggle_theme: EventHandler<()>,
    on_reset: EventHandler<()>,
    on_toggle_sheet: EventHandler<()>,
) -> Element {
    let hdr_s = compact_header_style(palette);
    let nav_btn_s = compact_icon_button_style(palette, nav_toggle_active);
    let nav_stroke = if nav_toggle_active {
        palette.text
    } else {
        palette.text_muted
    };
    let theme_btn_s = compact_icon_button_style(palette, false);
    let reset_btn_s = compact_icon_button_style(palette, false);
    let sheet_btn_s = compact_icon_button_style(palette, sheet_open);
    let sheet_stroke = if sheet_open {
        palette.text
    } else {
        palette.text_muted
    };
    let theme_aria = if is_dark {
        "Switch to light theme"
    } else {
        "Switch to dark theme"
    };

    rsx! {
        div {
            style: "{hdr_s}",
            "data-workbench-compact-header": "true",

            div {
                style: "display: flex; flex-direction: row; align-items: center; gap: 6px; flex: 1; min-width: 0; overflow: hidden;",
                if show_sidebar_toggle {
                    button {
                        r#type: "button",
                        tabindex: "0",
                        aria_label: "Toggle story catalog sidebar",
                        aria_pressed: if nav_toggle_active { "true" } else { "false" },
                        style: "{nav_btn_s}",
                        onclick: move |_| on_toggle_nav.call(()),
                        onkeydown: move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                on_toggle_nav.call(());
                            }
                        },
                        SidebarIcon { stroke: nav_stroke }
                    }
                }
                nav {
                    aria_label: "Breadcrumb",
                    style: "display: flex; flex-direction: row; align-items: center; flex: 1; min-width: 0; overflow: hidden; font-family: sans-serif; font-size: 12px;",
                    span {
                        style: "display: block; min-width: 0; overflow: hidden; white-space: nowrap; font-weight: 500; color: {palette.text};",
                        "{breadcrumb_label}"
                    }
                }
            }

            div {
                style: "display: flex; flex-direction: row; align-items: center; gap: 4px; flex-shrink: 0;",
                if show_theme_toggle {
                    button {
                        r#type: "button",
                        tabindex: "0",
                        aria_label: "{theme_aria}",
                        aria_pressed: if is_dark { "true" } else { "false" },
                        "data-workbench-theme-toggle": "true",
                        "data-theme-icon": if is_dark { "sun" } else { "moon" },
                        style: "{theme_btn_s}",
                        onclick: move |_| on_toggle_theme.call(()),
                        onkeydown: move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                on_toggle_theme.call(());
                            }
                        },
                        if is_dark {
                            SunIcon { stroke: palette.text }
                        } else {
                            MoonIcon { stroke: palette.text }
                        }
                    }
                }

                button {
                    r#type: "button",
                    tabindex: "0",
                    aria_label: "Reset story state and controls",
                    "data-workbench-reset": "true",
                    style: "{reset_btn_s}",
                    onclick: move |_| on_reset.call(()),
                    onkeydown: move |evt: KeyboardEvent| {
                        if is_button_activation_key(&evt) {
                            evt.prevent_default();
                            on_reset.call(());
                        }
                    },
                    ResetIcon { stroke: palette.text }
                }

                button {
                    r#type: "button",
                    tabindex: "0",
                    aria_label: "Toggle inspector panel",
                    aria_pressed: if sheet_open { "true" } else { "false" },
                    "data-workbench-mobile-sheet-toggle": "true",
                    style: "{sheet_btn_s}",
                    onclick: move |_| on_toggle_sheet.call(()),
                    onkeydown: move |evt: KeyboardEvent| {
                        if is_button_activation_key(&evt) {
                            evt.prevent_default();
                            on_toggle_sheet.call(());
                        }
                    },
                    InspectorIcon { stroke: sheet_stroke }
                }
            }
        }
    }
}

/// Container-scoped translucent scrim dismissing open mobile overlays on click.
#[component]
pub(crate) fn MobileOverlayScrim(on_dismiss: EventHandler<()>) -> Element {
    let scrim_s = overlay_scrim_style();
    rsx! {
        div {
            style: "{scrim_s}",
            "data-story-overlay-scrim": "true",
            aria_hidden: "true",
            onclick: move |_| on_dismiss.call(()),
        }
    }
}

/// Left overlay catalog navigation drawer (`Compact` and `Medium` modes).
#[component]
pub(crate) fn MobileNavDrawer(
    palette: WorkbenchPalette,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    let drawer_s = mobile_nav_drawer_style(palette);
    let close_btn_s = compact_icon_button_style(palette, false);

    rsx! {
        div {
            role: "dialog",
            aria_modal: "true",
            aria_label: "Story catalog",
            tabindex: "-1",
            "data-workbench-sidebar": "true",
            "data-story-mobile-nav": "open",
            style: "{drawer_s}",
            onmounted: move |evt: MountedEvent| {
                spawn(async move {
                    let _ = evt.data().set_focus(true).await;
                });
            },
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    evt.stop_propagation();
                    on_close.call(());
                }
            },

            div {
                style: "display: flex; flex-direction: row; align-items: center; justify-content: space-between; height: 44px; flex-shrink: 0; padding: 0 8px 0 12px; gap: 6px; border-bottom: 1px solid {palette.border}; box-sizing: border-box;",
                div {
                    style: "display: flex; flex-direction: row; align-items: center; gap: 6px; flex-shrink: 0; white-space: nowrap;",
                    StorybooxusIcon { stroke: palette.text }
                    span {
                        style: "display: block; font-family: sans-serif; font-size: 12px; font-weight: 600; color: {palette.text};",
                        "Storybooxus"
                    }
                }
                button {
                    r#type: "button",
                    tabindex: "0",
                    aria_label: "Close story catalog",
                    "data-story-mobile-nav-close": "true",
                    style: "{close_btn_s}",
                    onclick: move |_| on_close.call(()),
                    onkeydown: move |evt: KeyboardEvent| {
                        if is_button_activation_key(&evt) {
                            evt.prevent_default();
                            on_close.call(());
                        }
                    },
                    CloseIcon { stroke: palette.text }
                }
            }

            {children}
        }
    }
}

/// Unified bottom inspector sheet (`Controls` | `Code` | `Events`) for `Compact` mode.
#[component]
pub(crate) fn MobileInspectorSheet(
    story: ErasedStory,
    context: StoryContext,
    embed: EmbedMode,
    palette: WorkbenchPalette,
    show_debug: bool,
    #[props(default)] code_default_styled: bool,
    #[props(default = true)] show_styled_toggle: bool,
    active_tab: InspectorTab,
    link_copied: Signal<bool>,
    on_select_tab: EventHandler<InspectorTab>,
    on_change: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let _rev = context.revision();
    let control_count = story.control_specs().len();
    let event_count = context.with_instance(|inst| inst.event_log().len());

    let sheet_s = mobile_bottom_sheet_style(palette);
    let hdr_s = mobile_sheet_header_style(palette);
    let tablist_s = mobile_sheet_tablist_style();
    let actions_s = mobile_sheet_actions_style();
    let close_btn_s = compact_icon_button_style(palette, false);
    let scroll_s = inspector_scroll_body_style();

    let tabs = [
        (
            InspectorTab::Controls,
            "controls",
            format!("Controls ({control_count})"),
        ),
        (InspectorTab::Code, "code", String::from("Code")),
        (
            InspectorTab::Events,
            "events",
            format!("Events ({event_count})"),
        ),
    ];

    rsx! {
        div {
            role: "dialog",
            aria_modal: "true",
            aria_label: "Story inspector",
            tabindex: "-1",
            "data-workbench-inspector": "true",
            "data-story-mobile-sheet": "open",
            style: "{sheet_s}",
            onmounted: move |evt: MountedEvent| {
                spawn(async move {
                    let _ = evt.data().set_focus(true).await;
                });
            },
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    evt.stop_propagation();
                    on_close.call(());
                }
            },

            div {
                style: "{hdr_s}",
                div {
                    role: "tablist",
                    aria_label: "Inspector panels",
                    style: "{tablist_s}",
                    for (tab, tab_slug, label) in tabs {
                        {
                            let is_active = active_tab == tab;
                            let tab_s = mobile_sheet_tab_style(palette, is_active);
                            rsx! {
                                button {
                                    r#type: "button",
                                    role: "tab",
                                    tabindex: "0",
                                    aria_selected: if is_active { "true" } else { "false" },
                                    "data-mobile-sheet-tab": "{tab_slug}",
                                    style: "{tab_s}",
                                    onclick: move |_| on_select_tab.call(tab),
                                    onkeydown: move |evt: KeyboardEvent| {
                                        if is_button_activation_key(&evt) {
                                            evt.prevent_default();
                                            on_select_tab.call(tab);
                                        }
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }
                }

                div {
                    style: "{actions_s}",
                    {copy_link_button(palette, link_copied, true)}
                    button {
                        r#type: "button",
                        tabindex: "0",
                        aria_label: "Close inspector",
                        "data-story-mobile-sheet-close": "true",
                        style: "{close_btn_s}",
                        onclick: move |_| on_close.call(()),
                        onkeydown: move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                on_close.call(());
                            }
                        },
                        CloseIcon { stroke: palette.text }
                    }
                }
            }

            div {
                style: "{scroll_s}",
                match active_tab {
                    InspectorTab::Controls => rsx! {
                        ControlsPanel {
                            context: context.clone(),
                            palette: palette,
                            on_change: move |_| on_change.call(()),
                        }
                    },
                    InspectorTab::Code => rsx! {
                        CodePanel {
                            story: story.clone(),
                            context: context.clone(),
                            embed: embed,
                            palette: palette,
                            show_debug: show_debug,
                            code_default_styled: code_default_styled,
                            show_styled_toggle: show_styled_toggle,
                            on_change: move |_| on_change.call(()),
                        }
                    },
                    InspectorTab::Events => rsx! {
                        EventLogPanel {
                            context: context.clone(),
                            palette: palette,
                        }
                    },
                }
            }
        }
    }
}
