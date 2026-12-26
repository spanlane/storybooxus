//! Full multi-story `<StoryWorkbench>` and single-story `<EmbeddedStoryWorkbench>` components.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use dioxus::prelude::*;
use storycore::{EmbedMode, StoryQuery, ThemeMode, ViewportPreset, WorkbenchLayoutMode};

use crate::components::code_panel::CodePanel;
use crate::components::controls_panel::ControlsPanel;
use crate::components::icons::{
    BottomPanelIcon, ChevronDownIcon, DesktopIcon, ExternalLinkIcon, InspectorIcon, MobileIcon,
    MoonIcon, ResetIcon, ResponsiveIcon, SearchIcon, SidebarIcon, StorybooxusIcon, SunIcon,
    TabletIcon,
};
use crate::components::is_button_activation_key;
use crate::components::mobile_chrome::{
    CompactHeader, MobileInspectorSheet, MobileNavDrawer, MobileOverlayScrim,
};
use crate::components::stage::StoryStage;
use crate::components::styles::{
    WorkbenchTheme, bottom_panel_style_with_height, center_column_style, center_pane_style,
    external_link_button_style, header_style, icon_button_style, inspector_header_title_style,
    inspector_panel_style_with_width, inspector_scroll_body_style, inspector_tab_bar_style,
    panel_resize_hairline_horizontal_style, panel_resize_hairline_vertical_style,
    panel_resize_sash_horizontal_style, panel_resize_sash_vertical_style, segmented_group_style,
    segmented_icon_button_style, sidebar_filter_input_style, sidebar_filter_wrap_style,
    sidebar_style_with_width, studio_body_style, toolbar_divider_style, toolbar_group_style,
    tree_dot_style, tree_group_header_style, tree_item_style, viewport_readout_style,
    workbench_root_style,
};
use crate::context::{StoryContext, apply_query_to_story_instance};
use crate::controller::DynStoryInstance;
use crate::story::{ErasedStory, StoryCatalog};

const LEFT_DEFAULT_WIDTH: u32 = 224;
const LEFT_MIN_WIDTH: u32 = 160;
const LEFT_MAX_WIDTH: u32 = 420;
const RIGHT_DEFAULT_WIDTH: u32 = 320;
const RIGHT_MIN_WIDTH: u32 = 240;
const RIGHT_MAX_WIDTH: u32 = 520;
const BOTTOM_DEFAULT_HEIGHT: u32 = 240;
const BOTTOM_MIN_HEIGHT: u32 = 120;
const BOTTOM_MAX_HEIGHT: u32 = 520;
const MIN_CENTER_WIDTH: u32 = 240;
const MIN_CANVAS_HEIGHT: u32 = 160;
const PANEL_SASH_PX: u32 = 5;
const STAGE_MIN_WIDTH: u32 = 320;
const STAGE_RESPONSIVE_SNAP_PX: u32 = 12;
const DRAG_THRESHOLD_PX: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveDrag {
    StageWidth,
    LeftPanel,
    RightPanel,
    BottomPanel,
}

pub(crate) fn clamp_left_width(
    raw: f64,
    body_width: Option<u32>,
    right_open: bool,
    right_width: u32,
) -> u32 {
    let max_w = match body_width {
        Some(bw) => {
            let reserved = MIN_CENTER_WIDTH
                + PANEL_SASH_PX
                + if right_open {
                    right_width.saturating_add(PANEL_SASH_PX)
                } else {
                    0
                };
            bw.saturating_sub(reserved)
                .clamp(LEFT_MIN_WIDTH, LEFT_MAX_WIDTH)
        }
        None => LEFT_MAX_WIDTH,
    };
    raw.round().clamp(LEFT_MIN_WIDTH as f64, max_w as f64) as u32
}

pub(crate) fn clamp_right_width(
    raw: f64,
    body_width: Option<u32>,
    left_open: bool,
    left_width: u32,
) -> u32 {
    let max_w = match body_width {
        Some(bw) => {
            let reserved = MIN_CENTER_WIDTH
                + PANEL_SASH_PX
                + if left_open {
                    left_width.saturating_add(PANEL_SASH_PX)
                } else {
                    0
                };
            bw.saturating_sub(reserved)
                .clamp(RIGHT_MIN_WIDTH, RIGHT_MAX_WIDTH)
        }
        None => RIGHT_MAX_WIDTH,
    };
    raw.round().clamp(RIGHT_MIN_WIDTH as f64, max_w as f64) as u32
}

pub(crate) fn clamp_bottom_height(raw: f64, body_height: Option<u32>) -> u32 {
    let max_h = match body_height {
        Some(bh) => bh
            .saturating_sub(MIN_CANVAS_HEIGHT + PANEL_SASH_PX)
            .clamp(BOTTOM_MIN_HEIGHT, BOTTOM_MAX_HEIGHT),
        None => BOTTOM_MAX_HEIGHT,
    };
    raw.round().clamp(BOTTOM_MIN_HEIGHT as f64, max_h as f64) as u32
}

pub(crate) fn format_viewport_readout_with_snap(
    pres_viewport: ViewportPreset,
    live_drag_width: Option<u32>,
    pane_max_w: u32,
) -> String {
    if let Some(w) = live_drag_width {
        if w.saturating_add(STAGE_RESPONSIVE_SNAP_PX) >= pane_max_w {
            String::from("Responsive")
        } else {
            format!("{w}px")
        }
    } else {
        match pres_viewport {
            ViewportPreset::Width(w) => format!("{w}px"),
            other => match other.dimensions() {
                Some((w, h)) => format!("{w}x{h}"),
                None => String::from("Responsive"),
            },
        }
    }
}

pub(crate) fn resolve_stage_drag_viewport(
    committed_w: u32,
    pane_max_w: u32,
    moved: bool,
    start_viewport: ViewportPreset,
) -> Option<ViewportPreset> {
    if !moved {
        return None;
    }
    let resolved = if committed_w.saturating_add(STAGE_RESPONSIVE_SNAP_PX) >= pane_max_w {
        ViewportPreset::Responsive
    } else {
        ViewportPreset::Width(committed_w)
    };
    if resolved == start_viewport {
        None
    } else {
        Some(resolved)
    }
}

/// Active right inspector tab in `<StoryWorkbench>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Controls,
    Code,
    Events,
}

/// Sidebar tree group: a CSF component name plus its individual stories (insertion order).
pub type TreeGroup = (String, Vec<ErasedStory>);

/// Groups catalog stories by CSF `component_name` (first-seen order), keeping only stories that
/// match `needle` (lower-cased substring of `component_name`, `title`, or `slug`; empty = all).
pub fn group_stories_by_component(catalog: &StoryCatalog, needle: &str) -> Vec<TreeGroup> {
    let needle = needle.trim().to_ascii_lowercase();
    let mut groups: Vec<TreeGroup> = Vec::new();
    for entry in catalog.stories() {
        let comp = entry.meta().component_name;
        let matches = needle.is_empty()
            || comp.to_ascii_lowercase().contains(&needle)
            || entry.meta().title.to_ascii_lowercase().contains(&needle)
            || entry.slug().to_ascii_lowercase().contains(&needle);
        if !matches {
            continue;
        }
        if let Some(group) = groups.iter_mut().find(|(name, _)| name == comp) {
            group.1.push(entry.clone());
        } else {
            groups.push((String::from(comp), vec![entry.clone()]));
        }
    }
    groups
}

/// Clears filter-scoped collapsed groups whenever the normalized filter needle
/// (`trim().to_ascii_lowercase()`) changes. Whitespace-only or case-only edits
/// that keep the same normalized needle preserve `filter_collapsed_groups`.
pub fn apply_sidebar_filter_input(
    prev_query: &str,
    next_query: &str,
    filter_collapsed_groups: &mut BTreeSet<String>,
) {
    if !next_query.trim().eq_ignore_ascii_case(prev_query.trim()) {
        filter_collapsed_groups.clear();
    }
}

/// Returns whether sidebar component group `comp_name` should be rendered open.
///
/// While `filter_needle` is non-empty, openness is tracked in
/// `filter_collapsed_groups` (auto-expanding matching groups until toggled).
/// When `filter_needle` is empty, openness falls back to `collapsed_groups`.
pub fn is_sidebar_group_open(
    filter_needle: &str,
    comp_name: &str,
    collapsed_groups: &BTreeSet<String>,
    filter_collapsed_groups: &BTreeSet<String>,
) -> bool {
    if !filter_needle.is_empty() {
        !filter_collapsed_groups.contains(comp_name)
    } else {
        !collapsed_groups.contains(comp_name)
    }
}

/// Toggles collapsed membership for `comp_name` in `filter_collapsed_groups`
/// while filtered, or in `collapsed_groups` when unfiltered.
pub fn toggle_sidebar_group(
    is_filtered: bool,
    comp_name: &str,
    collapsed_groups: &mut BTreeSet<String>,
    filter_collapsed_groups: &mut BTreeSet<String>,
) {
    let target = if is_filtered {
        filter_collapsed_groups
    } else {
        collapsed_groups
    };
    if target.contains(comp_name) {
        target.remove(comp_name);
    } else {
        target.insert(String::from(comp_name));
    }
}

/// URL synchronization options for [`sync_browser_query`].
#[derive(Debug, Clone, Copy)]
#[cfg_attr(
    not(all(feature = "web", target_arch = "wasm32")),
    allow(dead_code, reason = "fields are only read by the web query bridge")
)]
struct UrlOpts {
    include_story: bool,
    include_theme: bool,
    debug: bool,
}

fn sync_browser_query(_ctx: &StoryContext, _slug: &str, _embed: EmbedMode, _opts: UrlOpts) {
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    {
        let mut q = _ctx.to_query_with_options(_slug, _embed, _opts.include_theme, _opts.debug);
        if !_opts.include_story {
            q.story = None;
        }
        crate::query_web::sync_window_query(&q);
    }
}

fn read_initial_web_query() -> Option<StoryQuery> {
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    {
        crate::query_web::read_window_query().map(|(q, _)| q)
    }
    #[cfg(not(all(feature = "web", target_arch = "wasm32")))]
    {
        None
    }
}

fn instantiate_with_query(
    story: &ErasedStory,
    query: Option<&StoryQuery>,
    embed: EmbedMode,
) -> Box<dyn DynStoryInstance> {
    let mut inst = story.instantiate();
    if let Some(q) = query {
        let _ = apply_query_to_story_instance(story, inst.as_mut(), q, embed);
    }
    inst
}

/// Executes the G19 Full Reset contract strictly in order:
/// 1. Capture `preserved_pres` from the live instance
/// 2. Instantiate a fresh story instance (resetting all non-control runtime state)
/// 3. Re-apply the origin fixture (if any), else the origin preset (if any)
/// 4. Restore `preserved_pres` (theme, viewport, direction)
/// 5. Clear `event_log_mut()` and run `sync_runtime_after_remount()`
/// 6. Swap `instance_cell`
///
/// Callers must then bump the context's mount epoch and revision.
pub fn perform_full_reset(
    story: &ErasedStory,
    instance_cell: &Rc<RefCell<Box<dyn DynStoryInstance>>>,
) {
    let (preserved_pres, origin_fixture, origin_preset) = {
        let guard = instance_cell.borrow();
        (
            guard.presentation(),
            guard.origin_fixture().map(String::from),
            guard.origin_preset().map(String::from),
        )
    };
    let mut fresh = story.instantiate();
    let fixture = origin_fixture
        .as_deref()
        .and_then(|fid| story.fixtures().iter().find(|f| f.id == fid));
    if let Some(fixture) = fixture {
        let _ = fresh.apply_fixture(fixture);
    } else if let Some(pid) = origin_preset.as_deref()
        && let Some(preset) = story.presets().iter().find(|p| p.id == pid)
    {
        let _ = fresh.apply_preset(preset);
    }
    fresh.set_presentation(preserved_pres);
    fresh.event_log_mut().clear();
    fresh.sync_runtime_after_remount();
    *instance_cell.borrow_mut() = fresh;
}

/// Interactive multi-story or embedded 3-pane studio workbench built strictly with
/// GPU-safe plain Dioxus RSX.
#[component]
pub fn StoryWorkbench(
    catalog: StoryCatalog,
    #[props(default)] initial_query: Option<StoryQuery>,
    #[props(default)] embed: Option<EmbedMode>,
    #[props(default)] host_wrapper: Option<Callback<Element, Element>>,
    #[props(default)] class: Option<String>,
    #[props(default)] initial_tab: InspectorTab,
    #[props(default)] defer_web_query: bool,
    #[props(default)] theme: Option<ThemeMode>,
    #[props(default)] on_theme_change: Option<Callback<ThemeMode>>,
    #[props(default)] show_debug: bool,
    #[props(default)] code_default_styled: bool,
    #[props(default = true)] show_styled_toggle: bool,
    #[props(default)] workbench_theme: Option<WorkbenchTheme>,
    #[props(default)] selected_slug: Option<String>,
    #[props(default)] on_story_change: Option<Callback<String>>,
    #[props(default)] preview_href_base: Option<String>,
    #[props(default)] viewport_width: Option<u32>,
) -> Element {
    let should_defer_web_query = defer_web_query && initial_query.is_none();
    let effective_query = use_hook(|| {
        if should_defer_web_query {
            None
        } else {
            initial_query.clone().or_else(read_initial_web_query)
        }
    });

    let initial_story_slug = use_hook(|| {
        if let Some(ref slug) = selected_slug
            && let Some(found) = catalog.find(slug)
        {
            return String::from(found.slug());
        }
        if let Some(ref q) = effective_query
            && let Some(ref slug) = q.story
            && let Some(found) = catalog.find(slug)
        {
            return String::from(found.slug());
        }
        catalog
            .stories()
            .first()
            .map(|s| String::from(s.slug()))
            .unwrap_or_default()
    });

    let initial_embed = use_hook(|| {
        embed.unwrap_or_else(|| {
            effective_query
                .as_ref()
                .map(|q| q.embed)
                .unwrap_or(EmbedMode::Full)
        })
    });

    let mut active_slug = use_signal(|| initial_story_slug.clone());
    let mut embed_mode = use_signal(|| initial_embed);
    let mut search_query = use_signal(String::new);
    let mut sidebar_open = use_signal(|| catalog.stories().len() > 1);
    let mut right_open = use_signal(|| true);
    let mut collapsed_groups = use_signal(BTreeSet::<String>::new);
    let mut filter_collapsed_groups = use_signal(BTreeSet::<String>::new);
    let mut bottom_open = use_signal(|| true);
    let mut left_width = use_signal(|| LEFT_DEFAULT_WIDTH);
    let mut right_width = use_signal(|| RIGHT_DEFAULT_WIDTH);
    let mut bottom_height = use_signal(|| BOTTOM_DEFAULT_HEIGHT);
    let mut body_size = use_signal(|| None::<(u32, u32)>);
    let mut query_ready = use_signal(|| !should_defer_web_query);
    let last_selected_slug = use_hook(|| Rc::new(RefCell::new(selected_slug.clone())));
    let deferred_query_applied = use_hook(|| Rc::new(Cell::new(!should_defer_web_query)));
    let rev = use_signal(|| 0u64);
    let mount_epoch = use_signal(|| 0u64);
    let mut debug_from_query = use_signal(|| effective_query.as_ref().is_some_and(|q| q.debug));
    let mut pane_width = use_signal(|| None::<u32>);
    let mut active_drag = use_signal(|| None::<ActiveDrag>);
    let mut drag_moved = use_signal(|| false);
    let mut drag_start_pos = use_signal(|| 0.0f64);
    let mut drag_start_size = use_signal(|| 0u32);
    let mut live_drag_width = use_signal(|| None::<u32>);
    let link_copied = use_signal(|| false);
    #[cfg_attr(
        not(all(target_arch = "wasm32", feature = "web")),
        allow(unused_mut)
    )]
    let mut hydrated_window_width = use_signal(|| None::<u32>);
    let mut mobile_nav_open = use_signal(|| false);
    let mut mobile_sheet_open = use_signal(|| false);
    let mut mobile_sheet_tab = use_signal(|| initial_tab);
    let prev_layout_mode = use_hook(|| {
        Rc::new(Cell::new(WorkbenchLayoutMode::from_optional_width(
            viewport_width,
        )))
    });

    #[cfg(all(target_arch = "wasm32", feature = "web"))]
    use_effect(move || {
        if let Some(w) = web_sys::window()
            .and_then(|win| win.inner_width().ok())
            .and_then(|val| val.as_f64())
            .map(|v| v.round().max(0.0) as u32)
            .filter(|&w| w > 0)
            && *hydrated_window_width.peek() != Some(w)
        {
            hydrated_window_width.set(Some(w));
        }
    });

    let resolved_wb_theme = workbench_theme.unwrap_or_default();

    if catalog.stories().is_empty() {
        let palette = resolved_wb_theme.for_theme(theme.unwrap_or(ThemeMode::Light));
        let root_s = workbench_root_style(palette);
        return rsx! {
            div {
                style: "{root_s} padding: 16px;",
                p {
                    style: "margin: 0; font-family: sans-serif;",
                    "Story catalog is empty."
                }
            }
        };
    }

    let instance_cell = use_hook(|| {
        let initial_story = catalog
            .find(&initial_story_slug)
            .or_else(|| catalog.stories().first())
            .expect("non-empty catalog checked above");
        let inst =
            instantiate_with_query(initial_story, effective_query.as_ref(), initial_embed);
        Rc::new(RefCell::new(inst))
    });

    // Synchronize external `selected_slug` prop changes BEFORE reading `ctx.with_instance`
    // in this render pass (zero `ctx.bump()` during render; preserves active theme).
    if selected_slug != *last_selected_slug.borrow() {
        *last_selected_slug.borrow_mut() = selected_slug.clone();
        if *mobile_nav_open.peek() {
            mobile_nav_open.set(false);
        }
        if let Some(ref next_slug) = selected_slug
            && let Some(found) = catalog.find(next_slug)
            && found.slug() != active_slug.peek().as_str()
        {
            let preserved_theme = instance_cell.borrow().presentation().theme;
            let mut inst = found.instantiate();
            let pres = inst.presentation().with_theme(preserved_theme);
            inst.set_presentation(pres);
            *instance_cell.borrow_mut() = inst;
            active_slug.set(String::from(found.slug()));
        }
    }

    let ctx = StoryContext::from_shared(Rc::clone(&instance_cell), Some(rev))
        .with_mount_epoch(Some(mount_epoch));
    let _rev = ctx.revision();

    let story = catalog
        .find(&active_slug())
        .or_else(|| catalog.stories().first())
        .cloned()
        .expect("non-empty catalog checked above");

    {
        let applied_flag = Rc::clone(&deferred_query_applied);
        let catalog_eff = catalog.clone();
        let cell_eff = Rc::clone(&instance_cell);
        let ctx_eff = ctx.clone();
        let explicit_embed = embed;
        let locked_slug = selected_slug.clone();
        use_effect(move || {
            if applied_flag.replace(true) {
                return;
            }
            if let Some(q) = read_initial_web_query() {
                let q_embed = explicit_embed.unwrap_or(q.embed);
                let target_story = if locked_slug.is_some() {
                    None
                } else {
                    q.story
                        .as_deref()
                        .and_then(|slug| catalog_eff.find(slug))
                        .cloned()
                };
                if let Some(found) = target_story {
                    let mut inst = found.instantiate();
                    let _ = apply_query_to_story_instance(&found, inst.as_mut(), &q, q_embed);
                    *cell_eff.borrow_mut() = inst;
                    active_slug.set(String::from(found.slug()));
                } else if let Some(current_story) = catalog_eff
                    .find(&active_slug.peek())
                    .or_else(|| catalog_eff.stories().first())
                {
                    let mut guard = cell_eff.borrow_mut();
                    let _ = apply_query_to_story_instance(
                        current_story,
                        guard.as_mut(),
                        &q,
                        q_embed,
                    );
                }
                if explicit_embed.is_none() {
                    embed_mode.set(q.embed);
                }
                if q.debug {
                    debug_from_query.set(true);
                }
                ctx_eff.bump_mount_epoch();
                ctx_eff.bump();
            }
            query_ready.set(true);
        });
    }

    let current_embed = embed_mode();
    let is_ready = query_ready();
    let resolved_theme = theme.unwrap_or_else(|| ctx.with_instance(|inst| inst.presentation().theme));
    if current_embed == EmbedMode::Preview {
        return rsx! {
            StoryStage {
                story: story.clone(),
                embed: EmbedMode::Preview,
                host_wrapper: host_wrapper,
                class: class,
                context: Some(ctx),
                ready: Some(is_ready),
                workbench_theme: workbench_theme,
                theme: Some(resolved_theme),
            }
        };
    }

    let pres = ctx.with_instance(|inst| inst.presentation());
    let effective_debug = show_debug || debug_from_query();

    let effective_width = viewport_width
        .or_else(|| body_size().map(|(w, _)| w))
        .or_else(|| *hydrated_window_width.read());
    let layout_mode = WorkbenchLayoutMode::from_optional_width(effective_width);

    if prev_layout_mode.get() != layout_mode {
        prev_layout_mode.set(layout_mode);
        if *mobile_nav_open.peek() {
            mobile_nav_open.set(false);
        }
        if *mobile_sheet_open.peek() {
            mobile_sheet_open.set(false);
        }
        if active_drag.peek().is_some() {
            active_drag.set(None);
        }
        if *drag_moved.peek() {
            drag_moved.set(false);
        }
        if live_drag_width.peek().is_some() {
            live_drag_width.set(None);
        }
    }

    let is_compact = layout_mode == WorkbenchLayoutMode::Compact;
    let is_medium = layout_mode == WorkbenchLayoutMode::Medium;
    let effective_right_width = if is_medium {
        WorkbenchLayoutMode::clamp_medium_inspector_width(right_width(), RIGHT_MIN_WIDTH)
    } else {
        right_width()
    };

    let palette = resolved_wb_theme.for_theme(resolved_theme);
    let root_s = workbench_root_style(palette);
    let hdr_s = header_style(palette);
    let body_s = studio_body_style();
    let side_s = sidebar_style_with_width(palette, left_width(), false);
    let filter_wrap_s = sidebar_filter_wrap_style(palette);
    let filter_inp_s = sidebar_filter_input_style(palette);
    let center_s = center_pane_style(palette);
    let insp_s = inspector_panel_style_with_width(palette, effective_right_width, false);
    let tabs_s = inspector_tab_bar_style(palette);
    let scroll_s = inspector_scroll_body_style();
    let col_s = center_column_style();
    let dock_s = bottom_panel_style_with_height(palette, bottom_height(), false);
    let controls_hdr_s = inspector_header_title_style(palette);
    let v_sash_s = panel_resize_sash_vertical_style();
    let h_sash_s = panel_resize_sash_horizontal_style();
    let v_hairline_s = panel_resize_hairline_vertical_style(palette);
    let h_hairline_s = panel_resize_hairline_horizontal_style(palette);
    let grp_s = toolbar_group_style();
    let seg_s = segmented_group_style(palette);
    let div_s = toolbar_divider_style(palette);
    let readout_s = viewport_readout_style(palette);
    let class_attr = class.unwrap_or_default();
    let start_pres = pres;
    let start_viewport = pres.viewport;

    let include_story_in_query = selected_slug.is_none();
    let url_opts = UrlOpts {
        include_story: include_story_in_query,
        include_theme: theme.is_none(),
        debug: effective_debug,
    };
    let show_sidebar_toggle = catalog.stories().len() > 1;
    let inline_sidebar_open =
        layout_mode == WorkbenchLayoutMode::Desktop && show_sidebar_toggle && sidebar_open();
    let nav_toggle_active = if layout_mode.uses_nav_drawer() {
        show_sidebar_toggle && mobile_nav_open()
    } else {
        inline_sidebar_open
    };
    let show_mobile_nav =
        layout_mode.uses_nav_drawer() && show_sidebar_toggle && mobile_nav_open();
    let show_mobile_sheet =
        layout_mode.uses_bottom_sheet() && mobile_sheet_open() && !show_mobile_nav;
    let is_right_open = !is_compact && right_open();
    let is_bottom_open = !is_compact && bottom_open();
    let current_slug = story.slug();

    let pane_max_w = pane_width().unwrap_or(1280u32).max(STAGE_MIN_WIDTH);
    let viewport_readout =
        format_viewport_readout_with_snap(pres.viewport, live_drag_width(), pane_max_w);

    let finish_drag = {
        let ctx_commit = ctx.clone();
        move || {
            let Some(drag) = *active_drag.peek() else {
                return;
            };
            let moved = *drag_moved.peek();
            let committed = *live_drag_width.peek();
            active_drag.set(None);
            drag_moved.set(false);
            live_drag_width.set(None);
            if drag == ActiveDrag::StageWidth
                && let Some(w) = committed
            {
                let max_w = pane_width.peek().unwrap_or(1280u32).max(STAGE_MIN_WIDTH);
                if let Some(next_vp) =
                    resolve_stage_drag_viewport(w, max_w, moved, start_viewport)
                {
                    ctx_commit.set_presentation(start_pres.with_viewport(next_vp));
                    sync_browser_query(&ctx_commit, current_slug, embed_mode(), url_opts);
                }
            }
        }
    };
    let mut finish_drag_up = finish_drag.clone();
    let mut finish_drag_leave = finish_drag;

    let viewports = [
        ("Viewport: Responsive", ViewportPreset::Responsive),
        ("Viewport: Mobile", ViewportPreset::Mobile),
        ("Viewport: Tablet", ViewportPreset::Tablet),
        ("Viewport: Desktop", ViewportPreset::Desktop),
    ];

    // Build filtered CSF tree: Component -> individual Stories (first-seen order).
    let filter_needle = search_query().trim().to_ascii_lowercase();
    let tree_groups = group_stories_by_component(&catalog, &filter_needle);
    // Group size is counted over the unfiltered catalog so the flat/collapsible layout is stable.
    let group_story_total = |comp: &str| {
        catalog
            .stories()
            .iter()
            .filter(|e| e.meta().component_name == comp)
            .count()
    };
    let active_comp_total = group_story_total(story.meta().component_name);
    let breadcrumb_label = if active_comp_total > 1 {
        format!("{} / {}", story.meta().component_name, story.meta().title)
    } else {
        String::from(story.meta().component_name)
    };

    // Shared row renderer for indented story rows inside collapsible component groups.
    let render_story_row = |entry: &ErasedStory, label: String| -> Element {
        let entry_slug = entry.slug();
        let is_active = entry_slug == current_slug;
        let item_s = tree_item_style(palette, is_active);
        let dot_s = tree_dot_style(palette, is_active);
        let cell = Rc::clone(&instance_cell);
        let ctx_sel = ctx.clone();
        let entry_clone = entry.clone();
        let on_change_cb = on_story_change;
        let switching_component = entry_slug != current_slug;
        let mut select_story = move || {
            mobile_nav_open.set(false);
            let preserved_pres = cell.borrow().presentation();
            let mut next_inst = entry_clone.instantiate();
            next_inst.set_presentation(preserved_pres);
            next_inst.event_log_mut().clear();
            next_inst.sync_runtime_after_remount();
            *cell.borrow_mut() = next_inst;
            active_slug.set(String::from(entry_slug));
            ctx_sel.bump_mount_epoch();
            ctx_sel.bump();
            if switching_component && let Some(cb) = on_change_cb {
                cb.call(String::from(entry_slug));
            } else {
                sync_browser_query(&ctx_sel, entry_slug, embed_mode(), url_opts);
            }
        };
        let mut select_story_key = select_story.clone();
        rsx! {
            button {
                r#type: "button",
                tabindex: "0",
                "data-sidebar-story-slug": "{entry_slug}",
                aria_current: if is_active { Some("page") } else { None },
                style: "{item_s}",
                onclick: move |_| select_story(),
                onkeydown: move |evt: KeyboardEvent| {
                    if is_button_activation_key(&evt) {
                        evt.prevent_default();
                        select_story_key();
                    }
                },
                span {
                    style: "{dot_s}",
                }
                span { "{label}" }
            }
        }
    };

    let mut sidebar_body: Option<Element> = if inline_sidebar_open || show_mobile_nav {
        Some(rsx! {
            div {
                style: "padding: 10px; box-sizing: border-box;",
                div {
                    style: "{filter_wrap_s}",
                    SearchIcon { stroke: palette.text_muted }
                    input {
                        r#type: "text",
                        value: "{search_query}",
                        placeholder: "Filter stories...",
                        aria_label: "Filter stories",
                        style: "{filter_inp_s}",
                        oninput: move |evt: FormEvent| {
                            let next = evt.value();
                            {
                                let prev = search_query.peek();
                                if !next.trim().eq_ignore_ascii_case(prev.trim())
                                    && !filter_collapsed_groups.peek().is_empty()
                                {
                                    apply_sidebar_filter_input(
                                        &prev,
                                        &next,
                                        &mut filter_collapsed_groups.write(),
                                    );
                                }
                            }
                            search_query.set(next);
                        },
                    }
                }
            }
            div {
                style: "display: flex; flex-direction: column; flex: 1; min-height: 0; overflow-x: hidden; overflow-y: auto; padding: 0 8px 12px 8px; gap: 4px; box-sizing: border-box;",
                for (comp_name, entries) in tree_groups {
                    {
                        let total = group_story_total(&comp_name);
                        let is_filtered = !filter_needle.is_empty();
                        let is_group_open = is_sidebar_group_open(
                            &filter_needle,
                            &comp_name,
                            &collapsed_groups.read(),
                            &filter_collapsed_groups.read(),
                        );
                        let grp_hdr_s = tree_group_header_style(palette);
                        let chevron_wrap_s = if is_group_open {
                            "display: flex; align-items: center; justify-content: center;"
                        } else {
                            "display: flex; align-items: center; justify-content: center; transform: rotate(-90deg);"
                        };
                        let name_for_toggle = comp_name.clone();
                        let mut toggle_group = move || {
                            let mut collapsed = collapsed_groups.write();
                            let mut filter_collapsed = filter_collapsed_groups.write();
                            toggle_sidebar_group(
                                is_filtered,
                                &name_for_toggle,
                                &mut collapsed,
                                &mut filter_collapsed,
                            );
                        };
                        let mut toggle_group_key = toggle_group.clone();
                        rsx! {
                            div {
                                style: "display: flex; flex-direction: column; gap: 2px;",
                                button {
                                    r#type: "button",
                                    tabindex: "0",
                                    aria_expanded: if is_group_open { "true" } else { "false" },
                                    "data-sidebar-component": "{comp_name}",
                                    style: "{grp_hdr_s}",
                                    onclick: move |_| toggle_group(),
                                    onkeydown: move |evt: KeyboardEvent| {
                                        if is_button_activation_key(&evt) {
                                            evt.prevent_default();
                                            toggle_group_key();
                                        }
                                    },
                                    span {
                                        style: "{chevron_wrap_s}",
                                        ChevronDownIcon { stroke: palette.text_muted }
                                    }
                                    span {
                                        style: "display: block; flex: 1;",
                                        "{comp_name}"
                                    }
                                    span {
                                        style: "display: block; font-family: monospace; font-size: 10px; color: {palette.text_muted};",
                                        "{total}"
                                    }
                                }
                                if is_group_open {
                                    div {
                                        style: "display: flex; flex-direction: column; gap: 2px;",
                                        for entry in entries {
                                            {render_story_row(&entry, String::from(entry.meta().title))}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        })
    } else {
        None
    };

    let stage_resize_start = (!is_compact).then(|| {
        EventHandler::new(move |evt: MouseEvent| {
            let pane = pane_width.peek().unwrap_or(1280u32);
            let max_w = pane.max(STAGE_MIN_WIDTH);
            let start_w = match start_viewport {
                ViewportPreset::Width(w) => w.min(max_w),
                _ => max_w,
            };
            drag_start_pos.set(evt.client_coordinates().x);
            drag_start_size.set(start_w);
            drag_moved.set(false);
            live_drag_width.set(None);
            active_drag.set(Some(ActiveDrag::StageWidth));
        })
    });
    let stage_resize_reset = (!is_compact).then(|| {
        let ctx_reset = ctx.clone();
        EventHandler::new(move |_| {
            active_drag.set(None);
            drag_moved.set(false);
            live_drag_width.set(None);
            ctx_reset.set_presentation(start_pres.with_viewport(ViewportPreset::Responsive));
            sync_browser_query(&ctx_reset, current_slug, embed_mode(), url_opts);
        })
    });

    rsx! {
        div {
            class: if !class_attr.is_empty() { Some(class_attr) } else { None },
            style: "{root_s}",
            "data-story-workbench": "true",
            "data-layout-mode": "{layout_mode.slug()}",
            "data-theme": "{resolved_theme.slug()}",

            // Top Studio Header (Compact 44px bar vs Desktop/Medium 46px bar)
            if is_compact {
                CompactHeader {
                    palette: palette,
                    show_sidebar_toggle: show_sidebar_toggle,
                    nav_toggle_active: nav_toggle_active,
                    breadcrumb_label: breadcrumb_label,
                    show_theme_toggle: theme.is_none() || on_theme_change.is_some(),
                    is_dark: resolved_theme == ThemeMode::Dark,
                    sheet_open: mobile_sheet_open(),
                    on_toggle_nav: move |_| {
                        let next = !mobile_nav_open();
                        mobile_nav_open.set(next);
                        if next {
                            mobile_sheet_open.set(false);
                        }
                    },
                    on_toggle_theme: {
                        let is_dark = resolved_theme == ThemeMode::Dark;
                        let ctx_t = ctx.clone();
                        let controlled = theme.is_some();
                        move |_| {
                            let next_theme = if is_dark { ThemeMode::Light } else { ThemeMode::Dark };
                            if controlled {
                                if let Some(cb) = on_theme_change {
                                    cb.call(next_theme);
                                }
                            } else {
                                ctx_t.set_presentation(pres.with_theme(next_theme));
                                sync_browser_query(
                                    &ctx_t,
                                    current_slug,
                                    embed_mode(),
                                    url_opts,
                                );
                            }
                        }
                    },
                    on_reset: {
                        let cell_reset = Rc::clone(&instance_cell);
                        let story_reset = story.clone();
                        let ctx_r = ctx.clone();
                        move |_| {
                            perform_full_reset(&story_reset, &cell_reset);
                            ctx_r.bump_mount_epoch();
                            ctx_r.bump();
                            sync_browser_query(
                                &ctx_r,
                                current_slug,
                                embed_mode(),
                                url_opts,
                            );
                        }
                    },
                    on_toggle_sheet: move |_| {
                        let next = !mobile_sheet_open();
                        mobile_sheet_open.set(next);
                        if next {
                            mobile_nav_open.set(false);
                        }
                    },
                }
            } else {
            div {
                style: "{hdr_s}",
                // Left: Icon-only sidebar toggle + Storybooxus brand + breadcrumb
                div {
                    style: "{grp_s}",
                    if show_sidebar_toggle {
                        {
                            let btn_s = icon_button_style(palette, nav_toggle_active);
                            let icon_stroke = if nav_toggle_active {
                                palette.text
                            } else {
                                palette.text_muted
                            };
                            let uses_drawer = layout_mode.uses_nav_drawer();
                            let mut toggle_side = move || {
                                if uses_drawer {
                                    let next = !mobile_nav_open();
                                    mobile_nav_open.set(next);
                                    if next {
                                        mobile_sheet_open.set(false);
                                    }
                                } else {
                                    let next = !sidebar_open();
                                    sidebar_open.set(next);
                                }
                            };
                            let mut toggle_side_key = toggle_side;
                            rsx! {
                                button {
                                    r#type: "button",
                                    tabindex: "0",
                                    aria_label: "Toggle story catalog sidebar",
                                    aria_pressed: if nav_toggle_active { "true" } else { "false" },
                                    style: "{btn_s}",
                                    onclick: move |_| toggle_side(),
                                    onkeydown: move |evt: KeyboardEvent| {
                                        if is_button_activation_key(&evt) {
                                            evt.prevent_default();
                                            toggle_side_key();
                                        }
                                    },
                                    SidebarIcon { stroke: icon_stroke }
                                }
                            }
                        }
                    }

                    div {
                        style: "display: flex; flex-direction: row; align-items: center; gap: 6px; flex-shrink: 0; white-space: nowrap;",
                        StorybooxusIcon { stroke: palette.text }
                        span {
                            style: "display: block; font-family: sans-serif; font-size: 12px; font-weight: 600;",
                            "Storybooxus"
                        }
                    }

                    div {
                        style: "{div_s}",
                        aria_hidden: "true",
                    }

                    nav {
                        aria_label: "Breadcrumb",
                        style: "display: flex; flex-direction: row; align-items: center; gap: 6px; min-width: 0; overflow: hidden; font-family: sans-serif; font-size: 12px;",
                        span {
                            style: "display: block; font-weight: 500; color: {palette.text}; white-space: nowrap;",
                            "{breadcrumb_label}"
                        }
                    }
                }

                // Right: Viewport readout + Viewport icon group + Theme + Full Reset + opt-in Open + Inspector toggle
                div {
                    style: "{grp_s} flex-shrink: 0;",
                    // Live viewport dimension readout pill
                    span {
                        style: "{readout_s}",
                        "data-viewport-readout": "true",
                        "{viewport_readout}"
                    }

                    // Segmented viewport preset icon group
                    div {
                        role: "group",
                        aria_label: "Viewport presets",
                        style: "{seg_s}",
                        for (vp_aria, vp) in viewports {
                            {
                                let active = pres.viewport == vp;
                                let btn_s = segmented_icon_button_style(palette, active);
                                let icon_stroke = if active {
                                    palette.text
                                } else {
                                    palette.text_muted
                                };
                                let ctx_vp = ctx.clone();
                                let apply_vp = move || {
                                    let next = pres.with_viewport(vp);
                                    ctx_vp.set_presentation(next);
                                    sync_browser_query(
                                        &ctx_vp,
                                        current_slug,
                                        embed_mode(),
                                        url_opts,
                                    );
                                };
                                let apply_vp_key = apply_vp.clone();
                                rsx! {
                                    button {
                                        r#type: "button",
                                        tabindex: "0",
                                        aria_label: "{vp_aria}",
                                        aria_pressed: if active { "true" } else { "false" },
                                        style: "{btn_s}",
                                        onclick: move |_| apply_vp(),
                                        onkeydown: move |evt: KeyboardEvent| {
                                            if is_button_activation_key(&evt) {
                                                evt.prevent_default();
                                                apply_vp_key();
                                            }
                                        },
                                        match vp {
                                            ViewportPreset::Responsive => rsx! { ResponsiveIcon { stroke: icon_stroke } },
                                            ViewportPreset::Mobile => rsx! { MobileIcon { stroke: icon_stroke } },
                                            ViewportPreset::Tablet => rsx! { TabletIcon { stroke: icon_stroke } },
                                            ViewportPreset::Desktop | ViewportPreset::Custom(_, _) | ViewportPreset::Width(_) => rsx! { DesktopIcon { stroke: icon_stroke } },
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div {
                        style: "{div_s}",
                        aria_hidden: "true",
                    }

                    // Theme toggle (Light <-> Dark). Hidden when the host owns the theme
                    // (`theme: Some`) but supplied no `on_theme_change` callback.
                    if theme.is_none() || on_theme_change.is_some() {
                        {
                            let is_dark = resolved_theme == ThemeMode::Dark;
                            let btn_s = icon_button_style(palette, false);
                            let ctx_t = ctx.clone();
                            let controlled = theme.is_some();
                            let toggle_theme = move || {
                                let next_theme = if is_dark { ThemeMode::Light } else { ThemeMode::Dark };
                                if controlled {
                                    if let Some(cb) = on_theme_change {
                                        cb.call(next_theme);
                                    }
                                } else {
                                    ctx_t.set_presentation(pres.with_theme(next_theme));
                                    sync_browser_query(
                                        &ctx_t,
                                        current_slug,
                                        embed_mode(),
                                        url_opts,
                                    );
                                }
                            };
                            let toggle_theme_key = toggle_theme.clone();
                            let aria = if is_dark {
                                "Switch to light theme"
                            } else {
                                "Switch to dark theme"
                            };
                            rsx! {
                                button {
                                    r#type: "button",
                                    tabindex: "0",
                                    aria_label: "{aria}",
                                    aria_pressed: if is_dark { "true" } else { "false" },
                                    "data-workbench-theme-toggle": "true",
                                    "data-theme-icon": if is_dark { "sun" } else { "moon" },
                                    style: "{btn_s}",
                                    onclick: move |_| toggle_theme(),
                                    onkeydown: move |evt: KeyboardEvent| {
                                        if is_button_activation_key(&evt) {
                                            evt.prevent_default();
                                            toggle_theme_key();
                                        }
                                    },
                                    if is_dark {
                                        SunIcon { stroke: palette.text }
                                    } else {
                                        MoonIcon { stroke: palette.text }
                                    }
                                }
                            }
                        }
                    }

                    {copy_link_button(palette, link_copied, false)}

                    // Full Reset button (G19)
                    {
                        let btn_s = icon_button_style(palette, false);
                        let cell_reset = Rc::clone(&instance_cell);
                        let story_reset = story.clone();
                        let ctx_r = ctx.clone();
                        let do_reset = move || {
                            perform_full_reset(&story_reset, &cell_reset);
                            ctx_r.bump_mount_epoch();
                            ctx_r.bump();
                            sync_browser_query(
                                &ctx_r,
                                current_slug,
                                embed_mode(),
                                url_opts,
                            );
                        };
                        let do_reset_key = do_reset.clone();
                        rsx! {
                            button {
                                r#type: "button",
                                tabindex: "0",
                                aria_label: "Reset story state and controls",
                                "data-workbench-reset": "true",
                                style: "{btn_s}",
                                onclick: move |_| do_reset(),
                                onkeydown: move |evt: KeyboardEvent| {
                                    if is_button_activation_key(&evt) {
                                        evt.prevent_default();
                                        do_reset_key();
                                    }
                                },
                                ResetIcon { stroke: palette.text }
                            }
                        }
                    }

                    // Opt-in external preview link ONLY when preview_href_base is Some
                    if let Some(ref base) = preview_href_base {
                        {
                            let mut q = ctx.to_query_with_options(
                                current_slug,
                                EmbedMode::Full,
                                theme.is_none(),
                                effective_debug,
                            );
                            q.story = None;
                            let qs = q.to_query_str();
                            let href = format!(
                                "{}/{}{}",
                                base.trim_end_matches('/'),
                                current_slug,
                                qs
                            );
                            let link_s = external_link_button_style(palette);
                            rsx! {
                                a {
                                    href: "{href}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    aria_label: "Open preview in new tab",
                                    style: "{link_s}",
                                    ExternalLinkIcon { stroke: palette.text }
                                    span { "Open" }
                                }
                            }
                        }
                    }

                    div {
                        style: "{div_s}",
                        aria_hidden: "true",
                    }

                    // Bottom RSX Code dock toggle
                    {
                        let btn_s = icon_button_style(palette, is_bottom_open);
                        let icon_stroke = if is_bottom_open {
                            palette.text
                        } else {
                            palette.text_muted
                        };
                        let bottom_aria = if is_bottom_open {
                            "Hide code panel"
                        } else {
                            "Show code panel"
                        };
                        let mut toggle_bottom = move || {
                            let next = !bottom_open();
                            bottom_open.set(next);
                        };
                        let mut toggle_bottom_key = toggle_bottom;
                        rsx! {
                            button {
                                r#type: "button",
                                tabindex: "0",
                                aria_label: "{bottom_aria}",
                                aria_pressed: if is_bottom_open { "true" } else { "false" },
                                style: "{btn_s}",
                                onclick: move |_| toggle_bottom(),
                                onkeydown: move |evt: KeyboardEvent| {
                                    if is_button_activation_key(&evt) {
                                        evt.prevent_default();
                                        toggle_bottom_key();
                                    }
                                },
                                BottomPanelIcon { stroke: icon_stroke }
                            }
                        }
                    }

                    // Right Inspector Toggle
                    {
                        let btn_s = icon_button_style(palette, is_right_open);
                        let icon_stroke = if is_right_open {
                            palette.text
                        } else {
                            palette.text_muted
                        };
                        let mut toggle_right = move || {
                            let next = !right_open();
                            right_open.set(next);
                        };
                        let mut toggle_right_key = toggle_right;
                        rsx! {
                            button {
                                r#type: "button",
                                tabindex: "0",
                                aria_label: "Toggle inspector panel",
                                aria_pressed: if is_right_open { "true" } else { "false" },
                                style: "{btn_s}",
                                onclick: move |_| toggle_right(),
                                onkeydown: move |evt: KeyboardEvent| {
                                    if is_button_activation_key(&evt) {
                                        evt.prevent_default();
                                        toggle_right_key();
                                    }
                                },
                                InspectorIcon { stroke: icon_stroke }
                            }
                        }
                    }
                }
            }
            }

            // 3-Pane Studio Body: Left Unified Tree | Center Fluid Canvas | Right Docked Inspector
            div {
                style: "{body_s}",
                onresize: move |evt: ResizeEvent| {
                    if let Ok(size) = evt.data().get_content_box_size() {
                        let w = size.width.round().max(0.0) as u32;
                        let h = size.height.round().max(0.0) as u32;
                        if w > 0 && h > 0 && *body_size.peek() != Some((w, h)) {
                            body_size.set(Some((w, h)));
                        }
                    }
                },
                onmousemove: move |evt: MouseEvent| {
                    let Some(drag) = *active_drag.peek() else {
                        return;
                    };
                    let delta = match drag {
                        ActiveDrag::BottomPanel => {
                            evt.client_coordinates().y - *drag_start_pos.peek()
                        }
                        ActiveDrag::StageWidth | ActiveDrag::LeftPanel | ActiveDrag::RightPanel => {
                            evt.client_coordinates().x - *drag_start_pos.peek()
                        }
                    };
                    if !*drag_moved.peek() {
                        if delta.abs() < DRAG_THRESHOLD_PX {
                            return;
                        }
                        drag_moved.set(true);
                    }
                    let start = *drag_start_size.peek() as f64;
                    match drag {
                        ActiveDrag::StageWidth => {
                            let max_w = pane_width.peek().unwrap_or(1280u32).max(STAGE_MIN_WIDTH);
                            let clamped = (start + delta)
                                .round()
                                .clamp(STAGE_MIN_WIDTH as f64, max_w as f64)
                                as u32;
                            let snapped_w =
                                if clamped.saturating_add(STAGE_RESPONSIVE_SNAP_PX) >= max_w {
                                    max_w
                                } else {
                                    clamped
                                };
                            if *live_drag_width.peek() != Some(snapped_w) {
                                live_drag_width.set(Some(snapped_w));
                            }
                        }
                        ActiveDrag::LeftPanel => {
                            let bw = (*body_size.peek()).map(|(w, _)| w);
                            let next = clamp_left_width(
                                start + delta,
                                bw,
                                *right_open.peek(),
                                *right_width.peek(),
                            );
                            if *left_width.peek() != next {
                                left_width.set(next);
                            }
                        }
                        ActiveDrag::RightPanel => {
                            let bw = (*body_size.peek()).map(|(w, _)| w);
                            let mut next = clamp_right_width(
                                start - delta,
                                bw,
                                inline_sidebar_open,
                                *left_width.peek(),
                            );
                            if is_medium {
                                next = WorkbenchLayoutMode::clamp_medium_inspector_width(
                                    next,
                                    RIGHT_MIN_WIDTH,
                                );
                            }
                            if *right_width.peek() != next {
                                right_width.set(next);
                            }
                        }
                        ActiveDrag::BottomPanel => {
                            let bh = (*body_size.peek()).map(|(_, h)| h);
                            let next = clamp_bottom_height(start - delta, bh);
                            if *bottom_height.peek() != next {
                                bottom_height.set(next);
                            }
                        }
                    }
                },
                onmouseup: move |_| finish_drag_up(),
                onmouseleave: move |_| finish_drag_leave(),

                // Left Sidebar: Unified Storybook Tree (Desktop inline only)
                if inline_sidebar_open {
                    div {
                        style: "{side_s}",
                        "data-workbench-sidebar": "true",
                        if let Some(body) = sidebar_body.take() {
                            {body}
                        }
                    }
                }

                // Left Sidebar Resize Sash
                if inline_sidebar_open {
                    div {
                        style: "{v_sash_s}",
                        role: "separator",
                        aria_orientation: "vertical",
                        aria_label: "Resize sidebar",
                        "data-panel-resize-handle": "left",
                        onmousedown: move |evt: MouseEvent| {
                            drag_start_pos.set(evt.client_coordinates().x);
                            drag_start_size.set(*left_width.peek());
                            drag_moved.set(false);
                            live_drag_width.set(None);
                            active_drag.set(Some(ActiveDrag::LeftPanel));
                        },
                        ondoubleclick: move |_| {
                            active_drag.set(None);
                            drag_moved.set(false);
                            live_drag_width.set(None);
                            left_width.set(LEFT_DEFAULT_WIDTH);
                        },
                        div {
                            style: "{v_hairline_s}",
                        }
                    }
                }

                // Center column: stage canvas above the collapsible bottom RSX Code dock
                div {
                    style: "{col_s}",
                // Center Fluid Canvas Pane
                div {
                    style: "{center_s}",
                    "data-workbench-canvas": "true",
                    onresize: move |evt: ResizeEvent| {
                        if let Ok(size) = evt.data().get_content_box_size() {
                            let w = size.width.round().max(0.0) as u32;
                            if w > 0 && pane_width.peek().as_ref() != Some(&w) {
                                pane_width.set(Some(w));
                            }
                        }
                    },
                    StoryStage {
                        story: story.clone(),
                        embed: EmbedMode::Full,
                        host_wrapper: host_wrapper,
                        context: Some(ctx.clone()),
                        ready: Some(is_ready),
                        workbench_theme: workbench_theme,
                        theme: Some(resolved_theme),
                        resize_width_override: if is_compact { None } else { live_drag_width() },
                        on_resize_start: stage_resize_start,
                        on_resize_reset: stage_resize_reset,
                    }
                }

                // Bottom RSX Code Dock Resize Sash
                if is_bottom_open {
                    div {
                        style: "{h_sash_s}",
                        role: "separator",
                        aria_orientation: "horizontal",
                        aria_label: "Resize code panel",
                        "data-panel-resize-handle": "bottom",
                        onmousedown: move |evt: MouseEvent| {
                            drag_start_pos.set(evt.client_coordinates().y);
                            drag_start_size.set(*bottom_height.peek());
                            drag_moved.set(false);
                            live_drag_width.set(None);
                            active_drag.set(Some(ActiveDrag::BottomPanel));
                        },
                        ondoubleclick: move |_| {
                            active_drag.set(None);
                            drag_moved.set(false);
                            live_drag_width.set(None);
                            bottom_height.set(BOTTOM_DEFAULT_HEIGHT);
                        },
                        div {
                            style: "{h_hairline_s}",
                        }
                    }
                }

                // Bottom RSX Code dock spanning the full center column width
                if is_bottom_open {
                    div {
                        style: "{dock_s}",
                        "data-workbench-bottom-panel": "true",
                        div {
                            style: "{scroll_s}",
                            CodePanel {
                                story: story.clone(),
                                context: ctx.clone(),
                                embed: current_embed,
                                palette: palette,
                                show_debug: effective_debug,
                                code_default_styled: code_default_styled,
                                show_styled_toggle: show_styled_toggle,
                                on_change: {
                                    let ctx_fx = ctx.clone();
                                    move |_| {
                                        sync_browser_query(
                                            &ctx_fx,
                                            current_slug,
                                            embed_mode(),
                                            url_opts,
                                        );
                                    }
                                },
                            }
                        }
                    }
                }
                }

                // Right Controls Panel Resize Sash
                if is_right_open {
                    div {
                        style: "{v_sash_s}",
                        role: "separator",
                        aria_orientation: "vertical",
                        aria_label: "Resize controls panel",
                        "data-panel-resize-handle": "right",
                        onmousedown: move |evt: MouseEvent| {
                            drag_start_pos.set(evt.client_coordinates().x);
                            drag_start_size.set(effective_right_width);
                            drag_moved.set(false);
                            live_drag_width.set(None);
                            active_drag.set(Some(ActiveDrag::RightPanel));
                        },
                        ondoubleclick: move |_| {
                            active_drag.set(None);
                            drag_moved.set(false);
                            live_drag_width.set(None);
                            right_width.set(RIGHT_DEFAULT_WIDTH);
                        },
                        div {
                            style: "{v_hairline_s}",
                        }
                    }
                }

                // Right Docked Inspector (Controls only)
                if is_right_open {
                    div {
                        style: "{insp_s}",
                        "data-workbench-inspector": "true",
                        div {
                            style: "{tabs_s}",
                            div {
                                style: "display: flex; flex-direction: row; align-items: center; height: 100%;",
                                span {
                                    style: "{controls_hdr_s}",
                                    "Controls ({story.control_specs().len()})"
                                }
                            }
                        }
                        div {
                            style: "{scroll_s}",
                            {
                                let ctx_cb = ctx.clone();
                                rsx! {
                                    ControlsPanel {
                                        context: ctx.clone(),
                                        palette: palette,
                                        on_change: move |_| {
                                            sync_browser_query(
                                                &ctx_cb,
                                                current_slug,
                                                embed_mode(),
                                                url_opts,
                                            );
                                        },
                                    }
                                }
                            }
                        }
                    }
                }

                if show_mobile_nav || show_mobile_sheet {
                    MobileOverlayScrim {
                        on_dismiss: move |_| {
                            mobile_nav_open.set(false);
                            mobile_sheet_open.set(false);
                        },
                    }
                }

                if show_mobile_nav {
                    MobileNavDrawer {
                        palette: palette,
                        on_close: move |_| mobile_nav_open.set(false),
                        if let Some(body) = sidebar_body.take() {
                            {body}
                        }
                    }
                }

                if show_mobile_sheet {
                    MobileInspectorSheet {
                        story: story.clone(),
                        context: ctx.clone(),
                        embed: current_embed,
                        palette: palette,
                        show_debug: effective_debug,
                        code_default_styled: code_default_styled,
                        show_styled_toggle: show_styled_toggle,
                        active_tab: mobile_sheet_tab(),
                        link_copied: link_copied,
                        on_select_tab: move |tab: InspectorTab| mobile_sheet_tab.set(tab),
                        on_change: {
                            let ctx_sheet = ctx.clone();
                            move |_| {
                                sync_browser_query(
                                    &ctx_sheet,
                                    current_slug,
                                    embed_mode(),
                                    url_opts,
                                );
                            }
                        },
                        on_close: move |_| mobile_sheet_open.set(false),
                    }
                }

                if let Some(drag) = active_drag()
                    && drag_moved()
                {
                    {
                        let overlay_cursor = match drag {
                            ActiveDrag::BottomPanel => "row-resize",
                            ActiveDrag::StageWidth
                            | ActiveDrag::LeftPanel
                            | ActiveDrag::RightPanel => "col-resize",
                        };
                        rsx! {
                            div {
                                style: "position: absolute; top: 0; right: 0; bottom: 0; left: 0; z-index: 40; cursor: {overlay_cursor}; user-select: none; background-color: transparent;",
                                "data-resize-overlay": "true",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Convenience wrapper mounting a single [`ErasedStory`] inside `<StoryWorkbench>`
/// with the catalog sidebar automatically hidden.
#[component]
pub fn EmbeddedStoryWorkbench(
    story: ErasedStory,
    #[props(default)] initial_query: Option<StoryQuery>,
    #[props(default)] embed: Option<EmbedMode>,
    #[props(default)] host_wrapper: Option<Callback<Element, Element>>,
    #[props(default)] class: Option<String>,
    #[props(default)] initial_tab: InspectorTab,
    #[props(default)] defer_web_query: bool,
    #[props(default)] theme: Option<ThemeMode>,
    #[props(default)] on_theme_change: Option<Callback<ThemeMode>>,
    #[props(default)] show_debug: bool,
    #[props(default)] code_default_styled: bool,
    #[props(default = true)] show_styled_toggle: bool,
    #[props(default)] workbench_theme: Option<WorkbenchTheme>,
    #[props(default)] preview_href_base: Option<String>,
    #[props(default)] viewport_width: Option<u32>,
) -> Element {
    rsx! {
        StoryWorkbench {
            catalog: StoryCatalog::new().with_story(story),
            initial_query: initial_query,
            embed: embed,
            host_wrapper: host_wrapper,
            class: class,
            initial_tab: initial_tab,
            defer_web_query: defer_web_query,
            theme: theme,
            on_theme_change: on_theme_change,
            show_debug: show_debug,
            code_default_styled: code_default_styled,
            show_styled_toggle: show_styled_toggle,
            workbench_theme: workbench_theme,
            preview_href_base: preview_href_base,
            viewport_width: viewport_width,
        }
    }
}

#[cfg(feature = "web")]
pub(crate) fn copy_link_button(
    palette: crate::components::styles::WorkbenchPalette,
    mut copied: Signal<bool>,
    compact: bool,
) -> Element {
    use crate::components::icons::{CheckIcon, LinkIcon};
    let btn_s = if compact {
        crate::components::styles::compact_icon_button_style(palette, copied())
    } else {
        icon_button_style(palette, copied())
    };
    let label = if copied() { "Copied" } else { "Copy link" };
    rsx! {
        button {
            r#type: "button",
            tabindex: "0",
            aria_label: "{label}",
            "data-workbench-copy-link": "true",
            style: "{btn_s}",
            onclick: move |_| {
                #[cfg(target_arch = "wasm32")]
                crate::query_web::copy_current_url_to_clipboard();
                copied.set(true);
            },
            onmouseleave: move |_| copied.set(false),
            onblur: move |_| copied.set(false),
            if copied() {
                CheckIcon { stroke: palette.text }
            } else {
                LinkIcon { stroke: palette.text }
            }
        }
    }
}

#[cfg(not(feature = "web"))]
pub(crate) fn copy_link_button(
    _palette: crate::components::styles::WorkbenchPalette,
    _copied: Signal<bool>,
    _compact: bool,
) -> Element {
    VNode::empty()
}
