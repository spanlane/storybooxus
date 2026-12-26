//! Interactive GPU-safe `<ControlsPanel>` supporting all 6 [`storycore::ControlKind`] editors.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use storycore::{
    ControlBinding, ControlColor, ControlKind, ControlSpec, ControlValue, validate_control_value,
};

use crate::components::is_button_activation_key;
use crate::components::styles::{
    WorkbenchPalette, choice_pill_button_style, choice_segmented_button_style,
    choice_segmented_group_style, control_group_header_style, control_row_bool_style,
    control_row_style, error_text_style, input_style, muted_text_style, pill_button_style,
    swatch_style, toggle_thumb_style, toggle_track_style,
};
use crate::context::StoryContext;

/// Renders interactive hairline control rows for all opted-in [`ControlSpec`]s on the live story instance.
#[component]
pub fn ControlsPanel(
    context: StoryContext,
    palette: WorkbenchPalette,
    #[props(default)] on_change: Option<EventHandler<()>>,
) -> Element {
    let _rev = context.revision();
    let errors = use_signal(BTreeMap::<String, String>::new);

    let (specs, values) = context.with_instance(|inst| {
        (inst.control_specs().to_vec(), inst.control_values())
    });

    let muted_style = muted_text_style(palette);
    let err_s = error_text_style(palette);
    let grp_hdr_s = control_group_header_style(palette);

    if specs.is_empty() {
        return rsx! {
            div {
                style: "display: flex; flex-direction: column; padding: 14px; box-sizing: border-box;",
                p {
                    style: "margin: 0; {muted_style}",
                    "No interactive controls registered for this story."
                }
            }
        };
    }

    let current_of = |spec: &ControlSpec| -> ControlValue {
        values
            .get(&spec.key)
            .cloned()
            .unwrap_or_else(|| spec.default_value.clone())
    };
    let (story_only, regular): (Vec<ControlSpec>, Vec<ControlSpec>) = specs
        .into_iter()
        .partition(|spec| spec.binding == ControlBinding::StoryOnly);

    let mut rows: Vec<(Option<String>, ControlSpec)> =
        Vec::with_capacity(regular.len() + story_only.len());
    let mut last_category: Option<String> = None;
    for spec in regular {
        let cat = spec
            .category
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(String::from);
        let group_header = if cat != last_category {
            last_category = cat.clone();
            cat
        } else {
            None
        };
        rows.push((group_header, spec));
    }
    for (idx, spec) in story_only.into_iter().enumerate() {
        let header = (idx == 0).then(|| String::from("Story"));
        rows.push((header, spec));
    }

    rsx! {
        div {
            style: "display: flex; flex-direction: column; width: 100%; box-sizing: border-box;",
            for (group_header, spec) in rows {
                if let Some(header_label) = group_header {
                    div {
                        style: "{grp_hdr_s}",
                        "{header_label}"
                    }
                }
                {
                    let current = current_of(&spec);
                    let err_msg = errors.read().get(&spec.key).cloned();
                    render_control_row(
                        spec,
                        current,
                        err_msg,
                        context.clone(),
                        palette,
                        errors,
                        on_change,
                        &muted_style,
                        &err_s,
                    )
                }
            }
        }
    }
}

fn apply_remount(ctx: &StoryContext, remount: bool) {
    if remount {
        ctx.sync_runtime_after_remount();
        ctx.bump_mount_epoch();
    }
}

/// Fixed-height (`20px`) label header row showing the control key.
fn render_label_row(spec: &ControlSpec) -> Element {
    rsx! {
        div {
            style: "display: flex; flex-direction: row; align-items: center; gap: 6px; height: 20px; min-width: 0; overflow: hidden;",
            span {
                style: "display: block; min-width: 0; overflow: hidden; white-space: nowrap; font-family: monospace; font-size: 12px; font-weight: 500;",
                "{spec.key}"
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_control_row(
    spec: ControlSpec,
    current: ControlValue,
    err_msg: Option<String>,
    context: StoryContext,
    palette: WorkbenchPalette,
    mut errors: Signal<BTreeMap<String, String>>,
    on_change: Option<EventHandler<()>>,
    muted_style: &str,
    err_s: &str,
) -> Element {
    let inp_style = input_style(palette);
    let remount = spec.remount_on_change;
    let label_row = render_label_row(&spec);

    // Boolean toggle uses a compact horizontal hairline row with a flex-centered switch.
    if spec.kind == ControlKind::Toggle {
        let row_style = control_row_bool_style(palette);
        let checked = matches!(current, ControlValue::Boolean(true));
        let track_s = toggle_track_style(palette, checked);
        let thumb_s = toggle_thumb_style(palette, checked);
        let key = spec.key.clone();
        let ctx = context.clone();
        let mut apply_toggle = move || {
            let next = !checked;
            match ctx.set_control(&key, ControlValue::Boolean(next)) {
                Ok(()) => {
                    apply_remount(&ctx, remount);
                    errors.write().remove(&key);
                    if let Some(cb) = on_change {
                        cb.call(());
                    }
                }
                Err(e) => {
                    errors.write().insert(key.clone(), e.to_string());
                }
            }
        };
        let mut apply_toggle_key = apply_toggle.clone();
        let checked_str = if checked { "true" } else { "false" };

        return rsx! {
            div {
                style: "{row_style}",
                div {
                    style: "display: flex; flex-direction: column; gap: 2px; min-width: 0;",
                    {label_row}
                    if let Some(desc) = spec.description.filter(|d| !d.is_empty()) {
                        span {
                            style: "{muted_style}",
                            "{desc}"
                        }
                    } else if spec.label != spec.key {
                        span {
                            style: "{muted_style}",
                            "{spec.label}"
                        }
                    }
                    if let Some(err) = err_msg {
                        span {
                            style: "{err_s}",
                            "{err}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    role: "switch",
                    aria_checked: "{checked_str}",
                    aria_label: "{spec.label}",
                    tabindex: "0",
                    style: "{track_s}",
                    onclick: move |_| apply_toggle(),
                    onkeydown: move |evt: KeyboardEvent| {
                        if is_button_activation_key(&evt) {
                            evt.prevent_default();
                            apply_toggle_key();
                        }
                    },
                    span {
                        style: "{thumb_s}",
                    }
                }
            }
        };
    }

    let row_style = control_row_style(palette);

    let editor = match spec.kind {
        ControlKind::Toggle => unreachable!("handled above"),
        ControlKind::Choice => {
            let current_choice = match &current {
                ControlValue::Choice(s) | ControlValue::Text(s) => s.clone(),
                _ => current.to_query_string(),
            };
            let use_segmented = spec.options.len() <= 4;
            let group_style = if use_segmented {
                choice_segmented_group_style(palette)
            } else {
                String::from("display: flex; flex-direction: row; flex-wrap: wrap; gap: 4px;")
            };
            rsx! {
                div {
                    role: "radiogroup",
                    aria_label: "{spec.label}",
                    style: "{group_style}",
                    for opt in spec.options.clone() {
                        {
                            let selected = opt == current_choice;
                            let btn_s = if use_segmented {
                                choice_segmented_button_style(palette, selected)
                            } else {
                                choice_pill_button_style(palette, selected)
                            };
                            let checked_str = if selected { "true" } else { "false" };
                            let key = spec.key.clone();
                            let opt_val = opt.clone();
                            let ctx = context.clone();
                            let mut select_opt = move || {
                                match ctx.set_control(&key, ControlValue::Choice(opt_val.clone())) {
                                    Ok(()) => {
                                        apply_remount(&ctx, remount);
                                        errors.write().remove(&key);
                                        if let Some(cb) = on_change {
                                            cb.call(());
                                        }
                                    }
                                    Err(e) => {
                                        errors.write().insert(key.clone(), e.to_string());
                                    }
                                }
                            };
                            let mut select_opt_key = select_opt.clone();
                            rsx! {
                                button {
                                    r#type: "button",
                                    role: "radio",
                                    aria_checked: "{checked_str}",
                                    tabindex: "0",
                                    style: "{btn_s}",
                                    onclick: move |_| select_opt(),
                                    onkeydown: move |evt: KeyboardEvent| {
                                        if is_button_activation_key(&evt) {
                                            evt.prevent_default();
                                            select_opt_key();
                                        }
                                    },
                                    "{opt}"
                                }
                            }
                        }
                    }
                }
            }
        }
        ControlKind::Number | ControlKind::Range => {
            let is_int = matches!(spec.default_value, ControlValue::Integer(_));
            let current_f64 = match current {
                ControlValue::Integer(v) => v as f64,
                ControlValue::Float(v) => v,
                _ => 0.0,
            };
            let step = spec
                .bounds
                .and_then(|b| b.step)
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or(1.0);
            let min_bound = spec.bounds.and_then(|b| b.min);
            let max_bound = spec.bounds.and_then(|b| b.max);
            let val_str = current.to_query_string();
            let aria_min = min_bound.map(|v| v.to_string());
            let aria_max = max_bound.map(|v| v.to_string());
            let aria_now = current_f64.to_string();
            let step_btn_s = pill_button_style(palette, false);

            let spec_dec = spec.clone();
            let ctx_dec = context.clone();
            let mut apply_dec = move || {
                let mut next = current_f64 - step;
                if let Some(min) = min_bound {
                    next = next.max(min);
                }
                if let Some(max) = max_bound {
                    next = next.min(max);
                }
                let next_val = if is_int {
                    ControlValue::Integer(next.round() as i64)
                } else {
                    ControlValue::Float(next)
                };
                match validate_control_value(&spec_dec, &next_val)
                    .and_then(|()| ctx_dec.set_control(&spec_dec.key, next_val))
                {
                    Ok(()) => {
                        apply_remount(&ctx_dec, remount);
                        errors.write().remove(&spec_dec.key);
                        if let Some(cb) = on_change {
                            cb.call(());
                        }
                    }
                    Err(e) => {
                        errors.write().insert(spec_dec.key.clone(), e.to_string());
                    }
                }
            };
            let mut apply_dec_key = apply_dec.clone();

            let spec_inc = spec.clone();
            let ctx_inc = context.clone();
            let mut apply_inc = move || {
                let mut next = current_f64 + step;
                if let Some(min) = min_bound {
                    next = next.max(min);
                }
                if let Some(max) = max_bound {
                    next = next.min(max);
                }
                let next_val = if is_int {
                    ControlValue::Integer(next.round() as i64)
                } else {
                    ControlValue::Float(next)
                };
                match validate_control_value(&spec_inc, &next_val)
                    .and_then(|()| ctx_inc.set_control(&spec_inc.key, next_val))
                {
                    Ok(()) => {
                        apply_remount(&ctx_inc, remount);
                        errors.write().remove(&spec_inc.key);
                        if let Some(cb) = on_change {
                            cb.call(());
                        }
                    }
                    Err(e) => {
                        errors.write().insert(spec_inc.key.clone(), e.to_string());
                    }
                }
            };
            let mut apply_inc_key = apply_inc.clone();

            let key_in = spec.key.clone();
            let ctx_in = context.clone();

            rsx! {
                div {
                    style: "display: flex; flex-direction: row; align-items: center; gap: 6px;",
                    button {
                        r#type: "button",
                        tabindex: "0",
                        aria_label: "Decrease {spec.label}",
                        style: "{step_btn_s} height: 30px; min-width: 30px; padding: 0;",
                        onclick: move |_| apply_dec(),
                        onkeydown: move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                apply_dec_key();
                            }
                        },
                        "-"
                    }
                    input {
                        r#type: "number",
                        value: "{val_str}",
                        aria_label: "{spec.label}",
                        aria_valuenow: "{aria_now}",
                        aria_valuemin: aria_min,
                        aria_valuemax: aria_max,
                        style: "{inp_style} flex: 1; min-width: 0; font-family: monospace;",
                        oninput: move |evt: FormEvent| {
                            let raw = evt.value();
                            match ctx_in.parse_and_set_control(&key_in, &raw) {
                                Ok(()) => {
                                    apply_remount(&ctx_in, remount);
                                    errors.write().remove(&key_in);
                                    if let Some(cb) = on_change {
                                        cb.call(());
                                    }
                                }
                                Err(e) => {
                                    errors.write().insert(key_in.clone(), e.to_string());
                                }
                            }
                        },
                    }
                    button {
                        r#type: "button",
                        tabindex: "0",
                        aria_label: "Increase {spec.label}",
                        style: "{step_btn_s} height: 30px; min-width: 30px; padding: 0;",
                        onclick: move |_| apply_inc(),
                        onkeydown: move |evt: KeyboardEvent| {
                            if is_button_activation_key(&evt) {
                                evt.prevent_default();
                                apply_inc_key();
                            }
                        },
                        "+"
                    }
                }
            }
        }
        ControlKind::Text => {
            let val_str = match &current {
                ControlValue::Text(s) => s.clone(),
                _ => current.to_query_string(),
            };
            let key = spec.key.clone();
            let ctx = context.clone();
            rsx! {
                input {
                    r#type: "text",
                    value: "{val_str}",
                    aria_label: "{spec.label}",
                    style: "{inp_style} width: 100%;",
                    oninput: move |evt: FormEvent| {
                        let raw = evt.value();
                        match ctx.set_control(&key, ControlValue::Text(raw)) {
                            Ok(()) => {
                                apply_remount(&ctx, remount);
                                errors.write().remove(&key);
                                if let Some(cb) = on_change {
                                    cb.call(());
                                }
                            }
                            Err(e) => {
                                errors.write().insert(key.clone(), e.to_string());
                            }
                        }
                    },
                }
            }
        }
        ControlKind::Color => {
            let hex = match current {
                ControlValue::Color(c) => c.to_compact_hex(),
                _ => String::from("#000000"),
            };
            let sw_s = swatch_style(palette, &hex);
            let key = spec.key.clone();
            let ctx = context.clone();
            rsx! {
                div {
                    style: "display: flex; flex-direction: row; align-items: center; gap: 8px;",
                    div {
                        style: "{sw_s}",
                    }
                    input {
                        r#type: "text",
                        value: "{hex}",
                        placeholder: "#rrggbb",
                        aria_label: "{spec.label}",
                        style: "{inp_style} flex: 1; min-width: 0; font-family: monospace;",
                        oninput: move |evt: FormEvent| {
                            let raw = evt.value();
                            match ControlColor::from_hex(&raw)
                                .and_then(|color| ctx.set_control(&key, ControlValue::Color(color)))
                            {
                                Ok(()) => {
                                    apply_remount(&ctx, remount);
                                    errors.write().remove(&key);
                                    if let Some(cb) = on_change {
                                        cb.call(());
                                    }
                                }
                                Err(e) => {
                                    errors.write().insert(key.clone(), e.to_string());
                                }
                            }
                        },
                    }
                }
            }
        }
    };

    rsx! {
        div {
            style: "{row_style}",
            div {
                style: "display: flex; flex-direction: row; align-items: center; justify-content: space-between; gap: 8px; min-width: 0;",
                {label_row}
                span {
                    style: "{muted_style} min-width: 0; overflow: hidden; white-space: nowrap;",
                    "{spec.label}"
                }
            }
            if let Some(desc) = spec.description.filter(|d| !d.is_empty()) {
                p {
                    style: "margin: 0; {muted_style}",
                    "{desc}"
                }
            }
            {editor}
            if let Some(err) = err_msg {
                span {
                    style: "{err_s}",
                    "{err}"
                }
            }
        }
    }
}
