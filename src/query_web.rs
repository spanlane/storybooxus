//! Browser URL query synchronization (`window.location.search` + `History::replace_state`).

use storycore::{QueryDiagnostic, StoryQuery};
use wasm_bindgen::JsValue;

/// Reads and parses the current browser `window.location.search` into a [`StoryQuery`].
///
/// Returns `None` if `window` or `location.search` is unavailable.
pub fn read_window_query() -> Option<(StoryQuery, Vec<QueryDiagnostic>)> {
    let window = web_sys::window()?;
    let search = window.location().search().ok()?;
    Some(StoryQuery::from_query_str(&search))
}

/// Replaces the current browser URL query string using `history.replaceState`,
/// preserving `window.location.pathname` and `window.location.hash`.
///
/// No-ops safely if `window`, `location`, or `history` is unavailable.
pub fn sync_window_query(query: &StoryQuery) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let location = window.location();
    let pathname = location.pathname().unwrap_or_default();
    let hash = location.hash().unwrap_or_default();
    let qs = query.to_query_str();
    let next_url = format!("{pathname}{qs}{hash}");

    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&next_url));
    }
}

/// Writes `text` to the browser clipboard via `navigator.clipboard.writeText` (fire and forget).
///
/// No-ops safely if `window` is unavailable or the clipboard API rejects the write.
pub fn copy_text_to_clipboard(text: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    // The returned promise is intentionally dropped (fire and forget).
    let _ = window.navigator().clipboard().write_text(text);
}

/// Copies the current `window.location.href` to the clipboard.
pub fn copy_current_url_to_clipboard() {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(href) = window.location().href() {
        copy_text_to_clipboard(&href);
    }
}
