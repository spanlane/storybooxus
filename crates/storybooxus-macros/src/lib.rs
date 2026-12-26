#![forbid(unsafe_code)]

//! Procedural `story_rsx!` macro generating paired live Dioxus rendering and dynamic
//! headless + styled RSX codegen closures from a single RSX source of truth.

mod expand;
mod format;
mod parse;

use proc_macro::TokenStream;
use proc_macro2::Span;
use syn::{Ident, Path, parse_macro_input, parse_quote};

/// Compiles a single RSX template into a `StoryView<S>` containing:
/// 1. the live Dioxus stage renderer (`|state, ctx| -> Element`),
/// 2. the dynamic headless RSX codegen callback (`|state, include_defaults| -> String`), and
/// 3. the dynamic styled RSX codegen callback retaining `class` and `style` props.
#[proc_macro]
pub fn story_rsx(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as parse::StoryRsxInput);
    expand::expand_story_rsx(parsed)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

pub(crate) fn resolve_storybooxus_crate_path() -> Path {
    if let Ok(found) = proc_macro_crate::crate_name("storybooxus") {
        return match found {
            proc_macro_crate::FoundCrate::Itself => parse_quote!(::storybooxus),
            proc_macro_crate::FoundCrate::Name(name) => {
                let ident = Ident::new(&name, Span::call_site());
                parse_quote!(::#ident)
            }
        };
    }
    parse_quote!(::storybooxus)
}
