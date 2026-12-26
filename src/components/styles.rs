//! GPU-safe inline style builders and Light/Dark workbench palette tokens.
//!
//! All inline CSS strictly obeys the strict GPU-safe inline CSS property allowlist and
//! `storycore::style_audit` rules:
//! - single-token `font-family` (`sans-serif` or `monospace`)
//! - `px`/`0` `border-radius` (never `%`)
//! - `#rrggbb`/`rgba(...)`/`transparent` colors (never `hsl`/`hsla`/`oklch`/`var(--*)`)
//! - `px`/`%`/`auto`/`0` lengths (never `vh`/`vw`/`calc(...)`/`min(...)`/`max(...)`)
//! - `flex`/`grid`/`block`/`none` `display` (never `display: inline`)
//! - zero `background-image` / `radial-gradient`

use storycore::{EmbedMode, PresentationSpec, ThemeMode, ViewportPreset};

/// Color tokens for Light and Dark workbench surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkbenchPalette {
    pub bg: &'static str,
    pub surface: &'static str,
    pub surface_subtle: &'static str,
    pub border: &'static str,
    pub text: &'static str,
    pub text_muted: &'static str,
    pub accent: &'static str,
    pub accent_text: &'static str,
    pub accent_soft: &'static str,
    pub danger: &'static str,
    pub danger_soft: &'static str,
    pub badge_bg: &'static str,
    pub badge_text: &'static str,
    pub code_bg: &'static str,
    pub code_text: &'static str,
    pub stage_bg: &'static str,
}

impl WorkbenchPalette {
    /// Light workbench surface tokens (monochrome neutral palette).
    pub const fn light() -> Self {
        Self {
            bg: "#ffffff",
            surface: "#fafafa",
            surface_subtle: "#f4f4f5",
            border: "#e4e4e7",
            text: "#171717",
            text_muted: "#52525b",
            accent: "#18181b",
            accent_text: "#fafafa",
            accent_soft: "#e4e4e7",
            danger: "#dc2626",
            danger_soft: "#fee2e2",
            badge_bg: "#e4e4e7",
            badge_text: "#52525b",
            code_bg: "#141414",
            code_text: "#f4f4f5",
            stage_bg: "#ffffff",
        }
    }

    /// Dark workbench surface tokens (monochrome neutral palette).
    pub const fn dark() -> Self {
        Self {
            bg: "#0d0d0d",
            surface: "#121214",
            surface_subtle: "#27272a",
            border: "#232327",
            text: "#f4f4f5",
            text_muted: "#a1a1aa",
            accent: "#f4f4f5",
            accent_text: "#111113",
            accent_soft: "#27272a",
            danger: "#f87171",
            danger_soft: "#450a0a",
            badge_bg: "#27272a",
            badge_text: "#a1a1aa",
            code_bg: "#09090b",
            code_text: "#f4f4f5",
            stage_bg: "#0d0d0d",
        }
    }

    /// Resolves a palette for a given [`ThemeMode`] (`System` defaults to Light).
    pub const fn for_theme(theme: ThemeMode) -> Self {
        match theme {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light | ThemeMode::System => Self::light(),
        }
    }
}

/// Optional Light/Dark [`WorkbenchPalette`] pair for overriding workbench chrome colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkbenchTheme {
    pub light: WorkbenchPalette,
    pub dark: WorkbenchPalette,
}

impl Default for WorkbenchTheme {
    fn default() -> Self {
        Self {
            light: WorkbenchPalette::light(),
            dark: WorkbenchPalette::dark(),
        }
    }
}

impl WorkbenchTheme {
    /// Resolves the palette for `theme` (`System` defaults to `self.light`).
    pub const fn for_theme(&self, theme: ThemeMode) -> WorkbenchPalette {
        match theme {
            ThemeMode::Dark => self.dark,
            ThemeMode::Light | ThemeMode::System => self.light,
        }
    }
}

/// Root borderless full-height column container style for `<StoryWorkbench>`.
pub fn workbench_root_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: column; width: 100%; height: 100%; min-height: 0; \
         background-color: {}; color: {}; font-family: sans-serif; font-size: 13px; \
         border: none; border-radius: 0; overflow: hidden; box-sizing: border-box;",
        p.bg, p.text
    )
}

/// 3-pane full-height studio body row (`left sidebar | center canvas | right inspector`).
pub fn studio_body_style() -> &'static str {
    "position: relative; z-index: 0; display: flex; flex-direction: row; flex: 1; min-height: 0; width: 100%; \
     overflow: hidden; box-sizing: border-box;"
}

/// Minimal 46px top studio header style (1px hairline bottom border, zero outer card border).
pub fn header_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: space-between; \
         height: 46px; flex-shrink: 0; padding: 0 12px; gap: 8px; \
         background-color: {}; border-bottom: 1px solid {}; box-sizing: border-box;",
        p.surface, p.border
    )
}

/// Left unified Storybook tree sidebar style (`224px`, 1px hairline right border).
pub fn sidebar_style(p: WorkbenchPalette) -> String {
    sidebar_style_with_width(p, 224, true)
}

/// Left unified Storybook tree sidebar style parameterized by width and optional right border.
pub fn sidebar_style_with_width(
    p: WorkbenchPalette,
    width_px: u32,
    with_border: bool,
) -> String {
    if with_border {
        format!(
            "display: flex; flex-direction: column; width: {width_px}px; flex-shrink: 0; min-height: 0; \
             background-color: {}; border-right: 1px solid {}; box-sizing: border-box; \
             overflow-x: hidden; overflow-y: auto;",
            p.surface, p.border
        )
    } else {
        format!(
            "display: flex; flex-direction: column; width: {width_px}px; flex-shrink: 0; min-height: 0; \
             background-color: {}; box-sizing: border-box; overflow-x: hidden; overflow-y: auto;",
            p.surface
        )
    }
}

/// Sidebar filter input wrapper style.
pub fn sidebar_filter_wrap_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; gap: 6px; height: 30px; \
         padding: 0 8px; background-color: {}; border: 1px solid {}; border-radius: 6px; \
         box-sizing: border-box;",
        p.bg, p.border
    )
}

/// Sidebar filter bare input style (nested inside [`sidebar_filter_wrap_style`]).
pub fn sidebar_filter_input_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; flex: 1; min-width: 0; padding: 0; border: none; outline: none; \
         background-color: transparent; color: {}; font-family: sans-serif; font-size: 12px; \
         box-sizing: border-box;",
        p.text
    )
}

/// Collapsible component group header button style in the left story tree.
pub fn tree_group_header_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; gap: 6px; width: 100%; \
         padding: 6px 8px; border: none; border-radius: 6px; background-color: transparent; \
         color: {}; font-family: sans-serif; font-size: 12px; font-weight: 500; \
         cursor: pointer; text-align: left; box-sizing: border-box;",
        p.text
    )
}

/// Indented child preset/story button style in the left tree (zero borders, subtle active pill).
pub fn tree_item_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg, weight) = if active {
        (p.accent_soft, p.text, "500")
    } else {
        ("transparent", p.text_muted, "400")
    };
    format!(
        "display: flex; flex-direction: row; align-items: center; gap: 8px; width: 100%; \
         padding: 5px 10px 5px 24px; border: none; border-radius: 6px; \
         background-color: {bg}; color: {fg}; font-family: sans-serif; font-size: 12px; \
         font-weight: {weight}; cursor: pointer; text-align: left; box-sizing: border-box;"
    )
}

/// Small circular dot indicator for left tree child items.
pub fn tree_dot_style(p: WorkbenchPalette, active: bool) -> String {
    let bg = if active { p.text } else { p.border };
    format!(
        "display: block; width: 6px; height: 6px; flex-shrink: 0; border-radius: 999px; \
         background-color: {bg};"
    )
}

/// Left catalog sidebar story item style (retained for backwards compatibility).
pub fn sidebar_item_style(p: WorkbenchPalette, active: bool) -> String {
    tree_item_style(p, active)
}

/// Center fluid canvas pane style (`position: relative; z-index: 0;` isolates stage stacking).
pub fn center_pane_style(p: WorkbenchPalette) -> String {
    format!(
        "position: relative; z-index: 0; display: flex; flex-direction: column; flex: 1; min-width: 0; \
         min-height: 0; overflow: auto; background-color: {}; box-sizing: border-box;",
        p.bg
    )
}

/// Center column hosting the stage canvas above the bottom RSX Code dock.
pub fn center_column_style() -> &'static str {
    "display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; \
     box-sizing: border-box;"
}

/// Collapsible bottom RSX Code dock style (`240px`, hairline top border).
pub fn bottom_panel_style(p: WorkbenchPalette) -> String {
    bottom_panel_style_with_height(p, 240, true)
}

/// Collapsible bottom RSX Code dock style parameterized by height and optional top border.
pub fn bottom_panel_style_with_height(
    p: WorkbenchPalette,
    height_px: u32,
    with_border: bool,
) -> String {
    if with_border {
        format!(
            "display: flex; flex-direction: column; height: {height_px}px; flex-shrink: 0; min-height: 0; \
             background-color: {}; border-top: 1px solid {}; box-sizing: border-box; \
             overflow: hidden;",
            p.surface, p.border
        )
    } else {
        format!(
            "display: flex; flex-direction: column; height: {height_px}px; flex-shrink: 0; min-height: 0; \
             background-color: {}; box-sizing: border-box; overflow: hidden;",
            p.surface
        )
    }
}

/// Right docked inspector panel style (`320px`, 1px hairline left border).
pub fn inspector_panel_style(p: WorkbenchPalette) -> String {
    inspector_panel_style_with_width(p, 320, true)
}

/// Right docked inspector panel style parameterized by width and optional left border.
pub fn inspector_panel_style_with_width(
    p: WorkbenchPalette,
    width_px: u32,
    with_border: bool,
) -> String {
    if with_border {
        format!(
            "display: flex; flex-direction: column; width: {width_px}px; flex-shrink: 0; min-height: 0; \
             background-color: {}; border-left: 1px solid {}; box-sizing: border-box; \
             overflow: hidden;",
            p.surface, p.border
        )
    } else {
        format!(
            "display: flex; flex-direction: column; width: {width_px}px; flex-shrink: 0; min-height: 0; \
             background-color: {}; box-sizing: border-box; overflow: hidden;",
            p.surface
        )
    }
}

/// Vertical panel resize sash hit area (`5px` wide, `col-resize`, `user-select: none`).
pub fn panel_resize_sash_vertical_style() -> &'static str {
    "display: flex; flex-direction: column; align-items: center; justify-content: center; \
     width: 5px; height: 100%; flex-shrink: 0; cursor: col-resize; user-select: none; \
     background-color: transparent; box-sizing: border-box;"
}

/// Horizontal panel resize sash hit area (`5px` tall, `row-resize`, `user-select: none`).
pub fn panel_resize_sash_horizontal_style() -> &'static str {
    "display: flex; flex-direction: row; align-items: center; justify-content: center; \
     width: 100%; height: 5px; flex-shrink: 0; cursor: row-resize; user-select: none; \
     background-color: transparent; box-sizing: border-box;"
}

/// Centered `1px` vertical hairline rendered inside [`panel_resize_sash_vertical_style`].
pub fn panel_resize_hairline_vertical_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; width: 1px; height: 100%; background-color: {};",
        p.border
    )
}

/// Centered `1px` horizontal hairline rendered inside [`panel_resize_sash_horizontal_style`].
pub fn panel_resize_hairline_horizontal_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; width: 100%; height: 1px; background-color: {};",
        p.border
    )
}

/// Plain right inspector panel header title style (zero tab underline).
pub fn inspector_header_title_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; align-items: center; font-family: sans-serif; font-size: 12px; \
         font-weight: 600; color: {};",
        p.text
    )
}

/// Right inspector underline tab strip container style.
pub fn inspector_tab_bar_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: space-between; \
         height: 40px; flex-shrink: 0; padding: 0 12px; border-bottom: 1px solid {}; \
         background-color: {}; box-sizing: border-box;",
        p.border, p.surface
    )
}

/// Right inspector underline tab button style (2px bottom border on active tab, zero solid fill).
pub fn inspector_tab_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (fg, border_bottom) = if active {
        (p.text, p.text)
    } else {
        (p.text_muted, "transparent")
    };
    format!(
        "display: flex; flex-direction: row; align-items: center; gap: 5px; height: 40px; \
         padding: 0 2px; border: none; border-bottom: 2px solid {border_bottom}; \
         background-color: transparent; color: {fg}; font-family: sans-serif; \
         font-size: 12px; font-weight: 500; cursor: pointer; box-sizing: border-box;"
    )
}

/// Right inspector scrollable content region style.
pub fn inspector_scroll_body_style() -> &'static str {
    "display: flex; flex-direction: column; flex: 1; min-height: 0; \
     overflow-x: hidden; overflow-y: auto; box-sizing: border-box;"
}

/// Segmented toolbar button group container style.
pub fn segmented_group_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; gap: 2px; \
         padding: 2px; background-color: {}; border: 1px solid {}; \
         border-radius: 7px; box-sizing: border-box;",
        p.bg, p.border
    )
}

/// Compact icon toolbar button style (subtle active fill, zero blinding solid white blocks).
pub fn icon_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg) = if active {
        (p.accent_soft, p.text)
    } else {
        ("transparent", p.text_muted)
    };
    format!(
        "display: flex; align-items: center; justify-content: center; gap: 4px; \
         height: 28px; width: 28px; flex-shrink: 0; padding: 0; font-family: sans-serif; \
         font-size: 12px; font-weight: 500; background-color: {bg}; color: {fg}; \
         border: none; border-radius: 6px; cursor: pointer; box-sizing: border-box;"
    )
}

/// Compact segmented viewport icon button style (24x24 inside [`segmented_group_style`]).
pub fn segmented_icon_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg) = if active {
        (p.accent_soft, p.text)
    } else {
        ("transparent", p.text_muted)
    };
    format!(
        "display: flex; align-items: center; justify-content: center; \
         height: 24px; width: 24px; padding: 0; background-color: {bg}; color: {fg}; \
         border: none; border-radius: 5px; cursor: pointer; box-sizing: border-box;"
    )
}

/// Vertical hairline divider between toolbar control groups.
pub fn toolbar_divider_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; width: 1px; height: 16px; flex-shrink: 0; background-color: {};",
        p.border
    )
}

/// Live viewport dimension readout pill style.
pub fn viewport_readout_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; align-items: center; height: 24px; flex-shrink: 0; white-space: nowrap; \
         padding: 0 8px; font-family: monospace; font-size: 11px; font-weight: 500; \
         background-color: {}; color: {}; border: 1px solid {}; \
         border-radius: 6px; box-sizing: border-box;",
        p.bg, p.text_muted, p.border
    )
}

/// External link `"Open"` anchor button style (Web-only opt-in preview link).
pub fn external_link_button_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; align-items: center; justify-content: center; gap: 5px; \
         height: 26px; flex-shrink: 0; white-space: nowrap; padding: 0 8px; \
         font-family: sans-serif; font-size: 12px; \
         font-weight: 500; background-color: {}; color: {}; border: 1px solid {}; \
         border-radius: 6px; cursor: pointer; text-decoration: none; box-sizing: border-box;",
        p.bg, p.text, p.border
    )
}

/// Main workbench column (retained for backwards compatibility).
pub fn main_column_style() -> &'static str {
    "display: flex; flex-direction: column; flex-grow: 1; min-width: 0; box-sizing: border-box;"
}

/// Top toolbar style (alias of [`header_style`]).
pub fn toolbar_style(p: WorkbenchPalette) -> String {
    header_style(p)
}

/// Horizontal toolbar group style.
pub fn toolbar_group_style() -> &'static str {
    "display: flex; flex-direction: row; align-items: center; gap: 6px; min-width: 0;"
}

/// Outer stage viewport wrapper style for [`EmbedMode::Full`].
///
/// `Responsive`, `Width(_)`, and `Desktop` are left-anchored with zero outer padding so the
/// frame (and its right-edge resize handle) sit flush; `Mobile`, `Tablet`, and `Custom` stay
/// centered with `24px` padding.
pub fn stage_outer_style(p: WorkbenchPalette, viewport: ViewportPreset) -> String {
    let (align, pad) = if viewport_is_flush(viewport) {
        ("flex-start", "0")
    } else {
        ("center", "24px")
    };
    format!(
        "display: flex; flex-direction: column; align-items: {align}; justify-content: {align}; \
         flex: 1; min-width: 0; min-height: 0; width: 100%; height: 100%; padding: {pad}; \
         background-color: {}; overflow: auto; box-sizing: border-box;",
        p.bg
    )
}

/// `true` for viewports rendered edge-to-edge and left-anchored in [`EmbedMode::Full`].
fn viewport_is_flush(viewport: ViewportPreset) -> bool {
    matches!(
        viewport,
        ViewportPreset::Responsive | ViewportPreset::Width(_) | ViewportPreset::Desktop
    )
}

/// Outer stage viewport wrapper style parameterized by [`EmbedMode`] and [`PresentationSpec`].
///
/// In [`EmbedMode::Preview`], falls back `pres.dimensions().unwrap_or((640, 480))` and emits
/// zero outer padding, margin, and border-radius with exact `width: {w}px; height: {h}px;
/// overflow: hidden;` so child geometry occupies `[0..w] x [0..h]` matching a GPU-safe canvas
/// even when stories default to [`ViewportPreset::Responsive`].
pub fn stage_outer_style_for(
    p: WorkbenchPalette,
    embed: EmbedMode,
    pres: PresentationSpec,
) -> String {
    match embed {
        EmbedMode::Preview => {
            let (w, h) = pres.viewport.preview_dimensions();
            format!(
                "display: flex; flex-direction: column; align-items: stretch; \
                 justify-content: flex-start; width: {w}px; height: {h}px; overflow: hidden; \
                 padding: 0; margin: 0; border-radius: 0; background-color: {}; \
                 box-sizing: border-box;",
                p.stage_bg
            )
        }
        EmbedMode::Full => stage_outer_style(p, pres.viewport),
    }
}

/// Inner stage frame style respecting presentation viewport dimensions and theme.
///
/// In [`EmbedMode::Full`]:
/// - `Responsive` and `Desktop` fill fluidly (`width: 100%; height: 100%; border: none;`).
/// - `Mobile` (`390x844`), `Tablet` (`768x1024`), and `Custom(w, h)` frame cleanly with
///   explicit `width`/`max-width`/`height`/`max-height` + `overflow: auto;` (never CSS `min(...)`).
pub fn stage_frame_style(p: WorkbenchPalette, pres: PresentationSpec) -> String {
    match pres.viewport {
        ViewportPreset::Responsive | ViewportPreset::Desktop => format!(
            "display: flex; flex-direction: column; align-items: center; justify-content: center; \
             width: 100%; height: 100%; border: none; border-radius: 0; \
             background-color: {}; color: {}; box-sizing: border-box;",
            p.bg, p.text
        ),
        ViewportPreset::Width(w) => format!(
            "display: flex; flex-direction: column; align-items: center; justify-content: center; \
             width: {w}px; max-width: 100%; height: 100%; \
             border: none; border-right: 1px solid {}; border-radius: 0; overflow: auto; \
             background-color: {}; color: {}; box-sizing: border-box;",
            p.border, p.bg, p.text
        ),
        ViewportPreset::Mobile | ViewportPreset::Tablet | ViewportPreset::Custom(_, _) => {
            let (w, h) = pres.dimensions().unwrap_or((390, 844));
            format!(
                "display: flex; flex-direction: column; align-items: center; justify-content: center; \
                 width: {w}px; max-width: 100%; height: {h}px; max-height: 100%; \
                 border: 1px solid {}; border-radius: 10px; overflow: auto; \
                 background-color: {}; color: {}; box-sizing: border-box;",
                p.border, p.bg, p.text
            )
        }
    }
}

/// Inner stage frame style parameterized by [`EmbedMode`] and [`PresentationSpec`].
///
/// In [`EmbedMode::Preview`], falls back `pres.dimensions().unwrap_or((640, 480))` and emits
/// zero padding, margin, border, and border-radius with exact `width: {w}px; height: {h}px;
/// overflow: hidden;`.
pub fn stage_frame_style_for(
    p: WorkbenchPalette,
    embed: EmbedMode,
    pres: PresentationSpec,
) -> String {
    match embed {
        EmbedMode::Preview => {
            let (w, h) = pres.viewport.preview_dimensions();
            format!(
                "display: flex; flex-direction: column; align-items: stretch; \
                 justify-content: flex-start; width: {w}px; height: {h}px; overflow: hidden; \
                 padding: 0; margin: 0; border-radius: 0; background-color: {}; color: {}; \
                 box-sizing: border-box;",
                p.stage_bg, p.text
            )
        }
        EmbedMode::Full => stage_frame_style(p, pres),
    }
}

/// Positioned wrapper hosting the stage frame and its right-edge resize handle.
pub fn stage_resize_wrapper_style(pres: PresentationSpec) -> String {
    let width = match pres.viewport {
        ViewportPreset::Width(w) => format!("{w}px"),
        _ => String::from("100%"),
    };
    format!(
        "position: relative; display: flex; flex-direction: column; flex-shrink: 0; \
         width: {width}; max-width: 100%; height: 100%; box-sizing: border-box;"
    )
}

/// Stage frame style nested inside [`stage_resize_wrapper_style`] (fills the wrapper).
pub fn stage_resizable_frame_style(p: WorkbenchPalette, pres: PresentationSpec) -> String {
    match pres.viewport {
        ViewportPreset::Width(_) => format!(
            "display: flex; flex-direction: column; align-items: center; justify-content: center; \
             width: 100%; height: 100%; border: none; border-right: 1px solid {}; \
             border-radius: 0; overflow: auto; \
             background-color: {}; color: {}; box-sizing: border-box;",
            p.border, p.bg, p.text
        ),
        _ => format!(
            "display: flex; flex-direction: column; align-items: center; justify-content: center; \
             width: 100%; height: 100%; border: none; border-radius: 0; \
             background-color: {}; color: {}; box-sizing: border-box;",
            p.bg, p.text
        ),
    }
}

/// Right-edge vertical drag handle hit area (`12px` wide).
pub fn stage_resize_handle_style() -> &'static str {
    "position: absolute; top: 0; right: 0; bottom: 0; width: 12px; display: flex; \
     flex-direction: column; align-items: center; justify-content: center; \
     cursor: col-resize; user-select: none; z-index: 10; box-sizing: border-box;"
}

/// Centered `4px x 36px` pill inside the resize handle.
pub fn stage_resize_pill_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; width: 4px; height: 36px; border-radius: 2px; background-color: {};",
        p.border
    )
}

/// Substory wrapper container style.
pub fn substory_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: column; gap: 8px; padding: 12px; \
         border: 1px solid {}; border-radius: 6px; background-color: {}; box-sizing: border-box;",
        p.border, p.surface
    )
}

/// Inspector container style (alias of [`inspector_panel_style`]).
pub fn inspector_container_style(p: WorkbenchPalette) -> String {
    inspector_panel_style(p)
}

/// Inspector tab bar style (alias of [`inspector_tab_bar_style`]).
pub fn tab_bar_style(p: WorkbenchPalette) -> String {
    inspector_tab_bar_style(p)
}

/// Inspector panel body style.
pub fn panel_body_style() -> &'static str {
    "display: flex; flex-direction: column; gap: 10px; padding: 14px; box-sizing: border-box;"
}

/// Hairline vertical control row style (zero per-row card borders).
pub fn control_row_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: column; gap: 6px; padding: 12px 14px; \
         border-bottom: 1px solid {}; box-sizing: border-box;",
        p.border
    )
}

/// Hairline horizontal boolean control row style (label/meta on left, toggle switch on right).
pub fn control_row_bool_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: space-between; \
         gap: 12px; padding: 12px 14px; border-bottom: 1px solid {}; box-sizing: border-box;",
        p.border
    )
}

/// Optional control group/category section header style.
pub fn control_group_header_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; padding: 8px 14px 4px 14px; font-family: sans-serif; font-size: 10px; \
         font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; \
         color: {}; background-color: {}; border-bottom: 1px solid {}; box-sizing: border-box;",
        p.text_muted, p.surface, p.border
    )
}

/// Flex-centered toggle switch track style (0px vertical thumb offset via `align-items: center`).
pub fn toggle_track_style(p: WorkbenchPalette, checked: bool) -> String {
    let (bg, border, justify) = if checked {
        (p.accent, p.accent, "flex-end")
    } else {
        (p.surface_subtle, p.border, "flex-start")
    };
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: {justify}; \
         width: 32px; height: 18px; padding: 0 2px; flex-shrink: 0; \
         background-color: {bg}; border: 1px solid {border}; border-radius: 999px; \
         cursor: pointer; box-sizing: border-box;"
    )
}

/// Flex-centered toggle switch thumb style (`14x14` inside `32x18` track).
pub fn toggle_thumb_style(p: WorkbenchPalette, checked: bool) -> String {
    let bg = if checked { p.accent_text } else { p.text_muted };
    format!(
        "display: block; width: 14px; height: 14px; flex-shrink: 0; \
         border-radius: 999px; background-color: {bg};"
    )
}

/// Compact segmented choice container style (for <= 4 options).
pub fn choice_segmented_group_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; gap: 2px; width: 100%; \
         padding: 2px; background-color: {}; border: 1px solid {}; border-radius: 6px; \
         box-sizing: border-box;",
        p.bg, p.border
    )
}

/// Compact segmented choice button style (for <= 4 options).
pub fn choice_segmented_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg) = if active {
        (p.accent_soft, p.text)
    } else {
        ("transparent", p.text_muted)
    };
    format!(
        "display: flex; align-items: center; justify-content: center; flex: 1; \
         padding: 4px 6px; border: none; border-radius: 4px; background-color: {bg}; \
         color: {fg}; font-family: sans-serif; font-size: 12px; font-weight: 500; \
         cursor: pointer; box-sizing: border-box;"
    )
}

/// Compact wrap pill choice button style (for 5+ options).
pub fn choice_pill_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg) = if active {
        (p.accent_soft, p.text)
    } else {
        (p.bg, p.text_muted)
    };
    format!(
        "display: flex; align-items: center; justify-content: center; \
         padding: 4px 8px; border: 1px solid {}; border-radius: 5px; background-color: {bg}; \
         color: {fg}; font-family: sans-serif; font-size: 12px; font-weight: 500; \
         cursor: pointer; box-sizing: border-box;",
        p.border
    )
}

/// Interactive pill/toolbar button style (subtle monochrome active fill).
pub fn pill_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg) = if active {
        (p.accent_soft, p.text)
    } else {
        (p.bg, p.text_muted)
    };
    format!(
        "display: flex; align-items: center; justify-content: center; gap: 4px; \
         padding: 4px 10px; font-family: sans-serif; font-size: 12px; font-weight: 500; \
         background-color: {bg}; color: {fg}; border: 1px solid {}; \
         border-radius: 6px; cursor: pointer; box-sizing: border-box;",
        p.border
    )
}

/// Switch toggle button style (retained for backwards compatibility; prefer [`toggle_track_style`]).
pub fn switch_button_style(p: WorkbenchPalette, checked: bool) -> String {
    toggle_track_style(p, checked)
}

/// Text/number input style.
pub fn input_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; height: 30px; padding: 0 8px; font-family: sans-serif; font-size: 12px; \
         background-color: {}; color: {}; border: 1px solid {}; border-radius: 6px; \
         outline: none; box-sizing: border-box;",
        p.bg, p.text, p.border
    )
}

/// Monospace code block style (`<pre>`).
pub fn code_block_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; margin: 0; padding: 12px; font-family: monospace; font-size: 12px; \
         line-height: 1.5; background-color: {}; color: {}; border: 1px solid {}; \
         border-radius: 6px; overflow-x: auto; white-space: pre; box-sizing: border-box;",
        p.code_bg, p.code_text, p.border
    )
}

/// Modified/category badge style.
pub fn badge_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; align-items: center; padding: 2px 6px; font-family: sans-serif; \
         font-size: 10px; font-weight: 500; background-color: {}; color: {}; \
         border-radius: 4px;",
        p.badge_bg, p.badge_text
    )
}

/// Color preview swatch style.
pub fn swatch_style(p: WorkbenchPalette, hex_color: &str) -> String {
    format!(
        "display: block; width: 24px; height: 24px; flex-shrink: 0; \
         background-color: {hex_color}; border: 1px solid {}; border-radius: 4px;",
        p.border
    )
}

/// Inline validation error message style.
pub fn error_text_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; font-family: sans-serif; font-size: 11px; color: {}; \
         background-color: {}; padding: 3px 6px; border-radius: 4px;",
        p.danger, p.danger_soft
    )
}

/// Muted helper/description text style.
pub fn muted_text_style(p: WorkbenchPalette) -> String {
    format!(
        "display: block; font-family: sans-serif; font-size: 11px; color: {}; \
         overflow-wrap: break-word;",
        p.text_muted
    )
}

/// Compact mobile 44px top header style (`< 768px`).
pub fn compact_header_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: space-between; \
         height: 44px; flex-shrink: 0; padding: 0 8px; gap: 6px; min-width: 0; overflow: hidden; \
         background-color: {}; border-bottom: 1px solid {}; box-sizing: border-box;",
        p.surface, p.border
    )
}

/// Touch-friendly `36x36` icon button style for compact mobile chrome.
pub fn compact_icon_button_style(p: WorkbenchPalette, active: bool) -> String {
    let (bg, fg) = if active {
        (p.accent_soft, p.text)
    } else {
        ("transparent", p.text_muted)
    };
    format!(
        "display: flex; align-items: center; justify-content: center; gap: 4px; \
         width: 36px; min-width: 36px; height: 36px; flex-shrink: 0; padding: 0; \
         font-family: sans-serif; font-size: 12px; font-weight: 500; \
         background-color: {bg}; color: {fg}; border: none; border-radius: 6px; \
         cursor: pointer; box-sizing: border-box;"
    )
}

/// Container-scoped scrim covering `studio_body` beneath mobile overlay panels (`z-index: 20`).
pub fn overlay_scrim_style() -> &'static str {
    "position: absolute; top: 0; right: 0; bottom: 0; left: 0; \
     background-color: rgba(0, 0, 0, 0.45); z-index: 20;"
}

/// Left overlay catalog drawer style scoped inside `studio_body` (`z-index: 30`).
pub fn mobile_nav_drawer_style(p: WorkbenchPalette) -> String {
    format!(
        "position: absolute; top: 0; bottom: 0; left: 0; width: 280px; max-width: 85%; \
         z-index: 30; display: flex; flex-direction: column; min-height: 0; \
         background-color: {}; border-right: 1px solid {}; box-sizing: border-box; \
         overflow-x: hidden; overflow-y: auto;",
        p.surface, p.border
    )
}

/// Bottom overlay inspector sheet style scoped inside `studio_body` (`height: 55%`, `z-index: 30`).
pub fn mobile_bottom_sheet_style(p: WorkbenchPalette) -> String {
    format!(
        "position: absolute; left: 0; right: 0; bottom: 0; height: 55%; z-index: 30; \
         display: flex; flex-direction: column; min-height: 0; \
         background-color: {}; border-top: 1px solid {}; box-sizing: border-box; \
         overflow: hidden;",
        p.surface, p.border
    )
}

/// Bottom sheet 44px header hosting scrollable tabs and fixed right actions.
pub fn mobile_sheet_header_style(p: WorkbenchPalette) -> String {
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: space-between; \
         height: 44px; flex-shrink: 0; padding: 0 8px; gap: 6px; min-width: 0; overflow: hidden; \
         background-color: {}; border-bottom: 1px solid {}; box-sizing: border-box;",
        p.surface, p.border
    )
}

/// Horizontally scrollable tablist container inside [`mobile_sheet_header_style`].
pub fn mobile_sheet_tablist_style() -> &'static str {
    "display: flex; flex-direction: row; align-items: center; flex: 1; min-width: 0; \
     gap: 2px; overflow-x: auto; overflow-y: hidden; box-sizing: border-box;"
}

/// Non-shrinking right action button container inside [`mobile_sheet_header_style`].
pub fn mobile_sheet_actions_style() -> &'static str {
    "display: flex; flex-direction: row; align-items: center; flex-shrink: 0; gap: 4px; \
     box-sizing: border-box;"
}

/// Touch-friendly bottom sheet tab button style (`min-height: 36px`).
pub fn mobile_sheet_tab_style(p: WorkbenchPalette, active: bool) -> String {
    let (fg, bg, border_bottom) = if active {
        (p.text, p.accent_soft, p.text)
    } else {
        (p.text_muted, "transparent", "transparent")
    };
    format!(
        "display: flex; flex-direction: row; align-items: center; justify-content: center; \
         gap: 4px; min-height: 36px; padding: 0 8px; white-space: nowrap; flex-shrink: 0; \
         border: none; border-bottom: 2px solid {border_bottom}; border-radius: 4px; \
         background-color: {bg}; color: {fg}; font-family: sans-serif; font-size: 12px; \
         font-weight: 500; cursor: pointer; box-sizing: border-box;"
    )
}
