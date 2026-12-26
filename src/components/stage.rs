//! Embeddable `<StoryStage>` and `<StorySubstory>` components with `<LensHost>` provenance.

use dioxus::prelude::*;
use storycore::{EmbedMode, StoryProvenance, StoryQuery, ThemeMode, ViewportPreset};

use crate::components::styles::{
    WorkbenchPalette, WorkbenchTheme, muted_text_style, stage_frame_style_for,
    stage_outer_style_for, stage_resize_handle_style, stage_resize_pill_style,
    stage_resize_wrapper_style, stage_resizable_frame_style, substory_style,
};
use crate::context::{StoryContext, apply_query_to_story_instance};
use crate::story::ErasedStory;

/// Dedicated keyed mount point for the story subtree.
///
/// `<StoryStage>` renders it inside a `for`-iterator fragment keyed by `{slug}:{epoch}` so a
/// mount-epoch bump performs a real Dioxus unmount/remount with an isolated hook scope, while
/// the explicit `theme` prop re-renders the story synchronously in the same pass.
#[component]
fn StoryMount(context: StoryContext, theme: ThemeMode) -> Element {
    let _rev = context.revision();
    context.render_with_theme(theme)
}

/// Embeddable story stage that mounts a story, applies presentation framing (theme, direction,
/// viewport), emits `data-story-*` and `data-lens-*` provenance attributes, and optionally
/// wraps its output via `host_wrapper` (e.g. for consumer `<LensHost>` integration).
#[component]
pub fn StoryStage(
    story: ErasedStory,
    #[props(default)] preset: Option<String>,
    #[props(default)] substory: Option<String>,
    #[props(default)] fixture: Option<String>,
    #[props(default)] query: Option<StoryQuery>,
    #[props(default)] embed: EmbedMode,
    #[props(default)] host_wrapper: Option<Callback<Element, Element>>,
    #[props(default)] class: Option<String>,
    #[props(default)] stage_id: Option<String>,
    #[props(default)] context: Option<StoryContext>,
    #[props(default)] ready: Option<bool>,
    #[props(default)] workbench_theme: Option<WorkbenchTheme>,
    #[props(default)] theme: Option<ThemeMode>,
    #[props(default)] resize_width_override: Option<u32>,
    #[props(default)] on_resize_start: Option<EventHandler<MouseEvent>>,
    #[props(default)] on_resize_reset: Option<EventHandler<()>>,
) -> Element {
    let owned_rev = use_signal(|| 0u64);
    let owned_epoch = use_signal(|| 0u64);
    let owned_ctx = use_hook(|| {
        if let Some(ext) = context.clone() {
            return ext;
        }
        let mut inst = story.instantiate();
        if let Some(ref q) = query {
            let _ = apply_query_to_story_instance(&story, inst.as_mut(), q, embed);
        }
        if let Some(ref preset_id) = preset
            && let Some(found) = story.presets().iter().find(|p| p.id == *preset_id)
        {
            let _ = inst.apply_preset(found);
        }
        if let Some(ref fixture_id) = fixture
            && let Some(found) = story.fixtures().iter().find(|f| f.id == *fixture_id)
        {
            let _ = inst.apply_fixture(found);
        }
        if let Some(ref sub_key) = substory
            && let Some(meta) = story.meta().substories.iter().find(|m| m.key == sub_key.as_str())
        {
            inst.select_substory(Some(meta.key));
        }
        StoryContext::new(inst, Some(owned_rev)).with_mount_epoch(Some(owned_epoch))
    });

    let ctx = context.unwrap_or(owned_ctx);
    use_context_provider(|| ctx.clone());

    let _rev = ctx.revision();
    let epoch = ctx.mount_epoch();

    let (pres, active_preset, active_substory) = ctx.with_instance(|inst| {
        (
            inst.presentation(),
            inst.active_preset().map(String::from),
            inst.active_substory().map(String::from),
        )
    });

    let effective_theme = theme.unwrap_or(pres.theme);
    let mut eff_pres = pres.with_theme(effective_theme);
    if embed == EmbedMode::Full
        && let Some(w) = resize_width_override
        && matches!(
            eff_pres.viewport,
            ViewportPreset::Responsive | ViewportPreset::Width(_)
        )
    {
        eff_pres = eff_pres.with_viewport(ViewportPreset::Width(w));
    }

    let provenance = story.provenance(active_substory.as_deref(), active_preset.as_deref());
    let lens_source = provenance.lens_source();
    let palette = workbench_theme.unwrap_or_default().for_theme(effective_theme);
    let outer_style = stage_outer_style_for(palette, embed, eff_pres);
    let dir_attr = pres.direction.slug();
    let theme_attr = effective_theme.slug();
    let embed_attr = embed.slug();
    let ready_attr = ready.map(|r| if r { "true" } else { "false" });
    let class_attr = class.unwrap_or_default();
    let id_attr = stage_id.unwrap_or_default();
    let slug = provenance.story_slug.clone();

    let resizable = embed == EmbedMode::Full
        && on_resize_start.is_some()
        && matches!(
            eff_pres.viewport,
            ViewportPreset::Responsive | ViewportPreset::Width(_)
        );

    let story_mount = rsx! {
        for e in std::iter::once(epoch) {
            StoryMount {
                key: "{slug}:{e}",
                context: ctx.clone(),
                theme: effective_theme,
            }
        }
    };

    let frame_el = if resizable {
        let wrapper_style = stage_resize_wrapper_style(eff_pres);
        let frame_style = stage_resizable_frame_style(palette, eff_pres);
        let handle_style = stage_resize_handle_style();
        let pill_style = stage_resize_pill_style(palette);
        rsx! {
            div {
                style: "{wrapper_style}",
                div {
                    style: "{frame_style}",
                    {story_mount}
                }
                div {
                    style: "{handle_style}",
                    role: "separator",
                    aria_label: "Resize stage width",
                    "data-stage-resize-handle": "true",
                    onmousedown: move |evt: MouseEvent| {
                        if let Some(cb) = on_resize_start {
                            cb.call(evt);
                        }
                    },
                    ondoubleclick: move |_| {
                        if let Some(cb) = on_resize_reset {
                            cb.call(());
                        }
                    },
                    div {
                        style: "{pill_style}",
                    }
                }
            }
        }
    } else {
        let frame_style = stage_frame_style_for(palette, embed, eff_pres);
        rsx! {
            div {
                style: "{frame_style}",
                {story_mount}
            }
        }
    };

    let stage_el = rsx! {
        div {
            id: if !id_attr.is_empty() { Some(id_attr) } else { None },
            class: if !class_attr.is_empty() { Some(class_attr) } else { None },
            style: "{outer_style}",
            dir: "{dir_attr}",
            "data-story-stage": "true",
            "data-story-ready": ready_attr,
            "data-story-slug": "{provenance.story_slug}",
            "data-story-preset": active_preset.clone(),
            "data-story-substory": active_substory.clone(),
            "data-story-embed": "{embed_attr}",
            "data-theme": "{theme_attr}",
            "data-lens-component": "{provenance.component_name}",
            "data-lens-source": lens_source,
            {frame_el}
        }
    };

    if let Some(wrapper) = host_wrapper {
        wrapper.call(stage_el)
    } else {
        stage_el
    }
}

/// Named substory section container emitting `data-story-substory`, `data-lens-component`,
/// and conditional `data-lens-source` (strictly when `source_file` is non-empty and `source_line >= 1`).
#[component]
pub fn StorySubstory(
    key_id: String,
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] component_name: Option<String>,
    #[props(default)] source_file: Option<String>,
    #[props(default)] source_line: Option<u32>,
    #[props(default)] class: Option<String>,
    children: Element,
) -> Element {
    let comp = component_name.unwrap_or_else(|| title.clone());
    let prov = StoryProvenance::here(
        key_id.clone(),
        comp,
        source_file.unwrap_or_default(),
        source_line.unwrap_or(0),
        0,
    )
    .with_substory_key(key_id.clone());
    let lens_source = prov.lens_source();
    let palette = WorkbenchPalette::light();
    let container_style = substory_style(palette);
    let desc_style = muted_text_style(palette);
    let class_attr = class.unwrap_or_default();

    rsx! {
        div {
            class: if !class_attr.is_empty() { Some(class_attr) } else { None },
            style: "{container_style}",
            "data-story-substory": "{key_id}",
            "data-lens-component": "{prov.component_name}",
            "data-lens-source": lens_source,
            div {
                style: "display: flex; flex-direction: column; gap: 2px;",
                span {
                    style: "display: block; font-family: sans-serif; font-size: 13px; font-weight: 600;",
                    "{title}"
                }
                if let Some(desc) = description.filter(|d| !d.is_empty()) {
                    p {
                        style: "margin: 0; {desc_style}",
                        "{desc}"
                    }
                }
            }
            div {
                style: "display: flex; flex-direction: column; gap: 8px;",
                {children}
            }
        }
    }
}
