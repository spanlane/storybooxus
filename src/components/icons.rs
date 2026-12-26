//! Minimal 14x14 GPU-safe inline `<svg>` icon components for `<StoryWorkbench>`.
//!
//! All icons strictly obey `storycore::style_audit` rules:
//! - allowed SVG primitives only (`svg`, `path`, `rect`, `line`, `polyline`, `circle`)
//! - explicit `#rrggbb` `stroke` (never `currentColor`)
//! - `viewBox="0 0 24 24"`, `fill="none"`, `stroke-width="2"`,
//!   `stroke-linecap="round"`, `stroke-linejoin="round"`

use dioxus::prelude::*;

/// Panel-left sidebar toggle icon.
#[component]
pub fn SidebarIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
            line { x1: "9", y1: "3", x2: "9", y2: "21" }
        }
    }
}

/// Responsive (fluid expand) viewport icon.
#[component]
pub fn ResponsiveIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            polyline { points: "15 3 21 3 21 9" }
            polyline { points: "9 21 3 21 3 15" }
            line { x1: "21", y1: "3", x2: "14", y2: "10" }
            line { x1: "3", y1: "21", x2: "10", y2: "14" }
        }
    }
}

/// Mobile smartphone viewport icon.
#[component]
pub fn MobileIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "14", height: "20", x: "5", y: "2", rx: "2", ry: "2" }
            line { x1: "12", y1: "18", x2: "12.01", y2: "18" }
        }
    }
}

/// Tablet viewport icon.
#[component]
pub fn TabletIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "16", height: "20", x: "4", y: "2", rx: "2", ry: "2" }
            line { x1: "12", y1: "18", x2: "12.01", y2: "18" }
        }
    }
}

/// Desktop monitor viewport icon.
#[component]
pub fn DesktopIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "20", height: "14", x: "2", y: "3", rx: "2" }
            line { x1: "8", y1: "21", x2: "16", y2: "21" }
            line { x1: "12", y1: "17", x2: "12", y2: "21" }
        }
    }
}

/// Light theme sun icon.
#[component]
pub fn SunIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            circle { cx: "12", cy: "12", r: "4" }
            line { x1: "12", y1: "2", x2: "12", y2: "4" }
            line { x1: "12", y1: "20", x2: "12", y2: "22" }
            line { x1: "4.93", y1: "4.93", x2: "6.34", y2: "6.34" }
            line { x1: "17.66", y1: "17.66", x2: "19.07", y2: "19.07" }
            line { x1: "2", y1: "12", x2: "4", y2: "12" }
            line { x1: "20", y1: "12", x2: "22", y2: "12" }
            line { x1: "6.34", y1: "17.66", x2: "4.93", y2: "19.07" }
            line { x1: "19.07", y1: "4.93", x2: "17.66", y2: "6.34" }
        }
    }
}

/// Dark theme moon icon.
#[component]
pub fn MoonIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" }
        }
    }
}

/// Left-to-right text direction icon.
#[component]
pub fn LtrIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            line { x1: "4", y1: "7", x2: "18", y2: "7" }
            line { x1: "4", y1: "12", x2: "14", y2: "12" }
            line { x1: "4", y1: "17", x2: "20", y2: "17" }
            polyline { points: "17 14 20 17 17 20" }
        }
    }
}

/// Right-to-left text direction icon.
#[component]
pub fn RtlIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            line { x1: "6", y1: "7", x2: "20", y2: "7" }
            line { x1: "10", y1: "12", x2: "20", y2: "12" }
            line { x1: "4", y1: "17", x2: "20", y2: "17" }
            polyline { points: "7 14 4 17 7 20" }
        }
    }
}

/// Reset controls icon.
#[component]
pub fn ResetIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" }
            polyline { points: "3 3 3 8 8 8" }
        }
    }
}

/// External link icon for opening standalone previews.
#[component]
pub fn ExternalLinkIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M15 3h6v6" }
            path { d: "M10 14 21 3" }
            path { d: "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" }
        }
    }
}

/// Sliders icon for the Controls inspector tab.
#[component]
pub fn ControlsIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            line { x1: "21", y1: "4", x2: "14", y2: "4" }
            line { x1: "10", y1: "4", x2: "3", y2: "4" }
            line { x1: "21", y1: "12", x2: "12", y2: "12" }
            line { x1: "8", y1: "12", x2: "3", y2: "12" }
            line { x1: "21", y1: "20", x2: "16", y2: "20" }
            line { x1: "12", y1: "20", x2: "3", y2: "20" }
            line { x1: "14", y1: "2", x2: "14", y2: "6" }
            line { x1: "8", y1: "10", x2: "8", y2: "14" }
            line { x1: "16", y1: "18", x2: "16", y2: "22" }
        }
    }
}

/// Angle-brackets icon for the Code inspector tab.
#[component]
pub fn CodeIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            polyline { points: "16 18 22 12 16 6" }
            polyline { points: "8 6 2 12 8 18" }
        }
    }
}

/// Pulse/activity icon for the Events inspector tab.
#[component]
pub fn EventsIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            polyline { points: "22 12 18 12 15 21 9 3 6 12 2 12" }
        }
    }
}

/// Downward chevron icon for collapsible tree group headers.
#[component]
pub fn ChevronDownIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            polyline { points: "6 9 12 15 18 9" }
        }
    }
}

/// Panel-right inspector toggle icon.
#[component]
pub fn InspectorIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
            line { x1: "15", y1: "3", x2: "15", y2: "21" }
        }
    }
}

/// Panel-bottom dock toggle icon.
#[component]
pub fn BottomPanelIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
            line { x1: "3", y1: "15", x2: "21", y2: "15" }
        }
    }
}

/// Magnifying glass search icon for the sidebar story filter.
#[component]
pub fn SearchIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "13",
            height: "13",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            circle { cx: "11", cy: "11", r: "8" }
            line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
        }
    }
}

/// Copy (two overlapping rectangles) icon.
#[component]
pub fn CopyIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            rect { width: "14", height: "14", x: "8", y: "8", rx: "2" }
            path { d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" }
        }
    }
}

/// Checkmark icon (copy confirmation).
#[component]
pub fn CheckIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            polyline { points: "20 6 9 17 4 12" }
        }
    }
}

/// Chain-link icon (copy link).
#[component]
pub fn LinkIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" }
            path { d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" }
        }
    }
}

/// Dismiss/close (`X`) icon for mobile overlay drawers and sheets.
#[component]
pub fn CloseIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            line { x1: "18", y1: "6", x2: "6", y2: "18" }
            line { x1: "6", y1: "6", x2: "18", y2: "18" }
        }
    }
}

/// Storybooxus brand mark: open book / stage emblem (`20x20`, GPU-safe primitives only).
#[component]
pub fn StorybooxusIcon(stroke: &'static str) -> Element {
    rsx! {
        svg {
            width: "20",
            height: "20",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "data-storybooxus-icon": "true",
            "aria-hidden": "true",
            path { d: "M12 6.5C10.2 5 7.6 4.5 4 4.5V18c3.6 0 6.2 0.5 8 2 1.8-1.5 4.4-2 8-2V4.5c-3.6 0-6.2 0.5-8 2Z" }
            line { x1: "12", y1: "6.5", x2: "12", y2: "20" }
            path { d: "M15.5 4.5V11l1.75-1.5L19 11V4.7", stroke: "#00a8d6", fill: "#00a8d6" }
        }
    }
}
