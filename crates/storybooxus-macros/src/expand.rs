use std::collections::BTreeSet;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, ExprLit, Lit, Path};

use crate::format::{
    ParsedFormatStr, collect_if_cond_bindings, collect_item_bindings, collect_pat_idents,
    collect_preamble_bindings, expr_contains_let, expr_references_any, format_expr_pretty,
    format_for_header_pretty, format_if_header_pretty, format_item_pretty, format_stmt_pretty,
    parse_dioxus_format_str,
};
use crate::parse::{
    DefaultIfMode, ElementMode, ForMode, IfMode, PropMode, RsxElement, RsxElse, RsxFor, RsxIf,
    RsxItem, RsxProp, StoryRsxInput,
};
use crate::resolve_storybooxus_crate_path;

pub(crate) fn expand_story_rsx(input: StoryRsxInput) -> syn::Result<TokenStream> {
    let sb = resolve_storybooxus_crate_path();
    let state_ident = &input.state_ident;
    let state_ty = &input.state_ty;
    let ctx_ident = &input.ctx_ident;

    let item_decls = &input.items;
    let setup_stmts = &input.setup;
    let preamble_stmts = &input.preamble;
    let stage_setup_stmts = &input.stage_setup;
    let import_lits = &input.imports;

    let mut symbolic_locals = collect_preamble_bindings(preamble_stmts);
    symbolic_locals.extend(collect_item_bindings(item_decls));
    let items_formatted: Vec<String> = item_decls.iter().map(format_item_pretty).collect();
    let preamble_formatted: Vec<String> = preamble_stmts.iter().map(format_stmt_pretty).collect();

    let live_items: Vec<TokenStream> = input.rsx.iter().map(expand_live_item).collect();

    let mut codegen_stmts = Vec::new();
    let mut styled_codegen_stmts = Vec::new();
    for item in &input.rsx {
        codegen_stmts.push(expand_codegen_item(
            item,
            &sb,
            &symbolic_locals,
            quote!(__story_roots),
            false,
        )?);
        styled_codegen_stmts.push(expand_codegen_item(
            item,
            &sb,
            &symbolic_locals,
            quote!(__story_roots),
            true,
        )?);
    }

    Ok(quote! {
        {
            #(#item_decls)*
            let __story_render = move |#state_ident: &#state_ty, #ctx_ident: &#sb::StoryRenderCtx<#state_ty>| -> ::dioxus::prelude::Element {
                #[allow(unused_variables)]
                {
                    #(#setup_stmts)*
                    #(#preamble_stmts)*
                    #(#stage_setup_stmts)*
                    ::dioxus::prelude::rsx! {
                        #(#live_items)*
                    }
                }
            };
            let __story_codegen = move |#state_ident: &#state_ty, __story_include_defaults: bool| -> ::std::string::String {
                #[allow(
                    unused_variables,
                    clippy::overly_complex_bool_expr,
                    clippy::nonminimal_bool,
                    clippy::bool_comparison,
                    clippy::needless_bool
                )]
                {
                    #(#setup_stmts)*
                    let mut __story_roots: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                    #(#codegen_stmts)*
                    #sb::storycore::render_rsx_snippet_with_items(
                        &[#(#import_lits),*],
                        &[#(#items_formatted),*],
                        &[#(#preamble_formatted),*],
                        &__story_roots,
                    )
                }
            };
            let __story_styled_codegen = move |#state_ident: &#state_ty, __story_include_defaults: bool| -> ::std::string::String {
                #[allow(
                    unused_variables,
                    clippy::overly_complex_bool_expr,
                    clippy::nonminimal_bool,
                    clippy::bool_comparison,
                    clippy::needless_bool
                )]
                {
                    #(#setup_stmts)*
                    let mut __story_roots: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                    #(#styled_codegen_stmts)*
                    #sb::storycore::render_rsx_snippet_with_items(
                        &[#(#import_lits),*],
                        &[#(#items_formatted),*],
                        &[#(#preamble_formatted),*],
                        &__story_roots,
                    )
                }
            };
            #sb::StoryView::new(__story_render, __story_codegen)
                .with_styled_codegen(__story_styled_codegen)
        }
    })
}

fn expand_live_item(item: &RsxItem) -> TokenStream {
    match item {
        RsxItem::Text(lit) => quote!(#lit),
        RsxItem::RawExpr(expr) => quote!({ #expr }),
        RsxItem::Element(el) => expand_live_element(el),
        RsxItem::If(if_node) => expand_live_if(if_node),
        RsxItem::For(for_node) => expand_live_for(for_node),
    }
}

fn expand_live_element(el: &RsxElement) -> TokenStream {
    let tag = el.tag.live_tokens();
    let props: Vec<TokenStream> = el
        .props
        .iter()
        .map(|p| {
            let name = p.name.live_tokens();
            if p.shorthand {
                quote!(#name,)
            } else {
                let val = &p.value;
                quote!(#name: #val,)
            }
        })
        .collect();
    let children: Vec<TokenStream> = el.children.iter().map(expand_live_item).collect();
    quote! {
        #tag {
            #(#props)*
            #(#children)*
        }
    }
}

fn expand_live_if(if_node: &RsxIf) -> TokenStream {
    let cond = &if_node.cond;
    let then_items: Vec<TokenStream> = if_node.then_branch.iter().map(expand_live_item).collect();
    let else_part = match &if_node.else_branch {
        None => quote!(),
        Some(RsxElse::ElseIf(next)) => {
            let next_ts = expand_live_if(next);
            quote!(else #next_ts)
        }
        Some(RsxElse::Else(items)) => {
            let else_items: Vec<TokenStream> = items.iter().map(expand_live_item).collect();
            quote!(else { #(#else_items)* })
        }
    };
    quote! {
        if #cond {
            #(#then_items)*
        } #else_part
    }
}

fn expand_live_for(for_node: &RsxFor) -> TokenStream {
    let pat = &for_node.pat;
    let iter = &for_node.iter;
    let body_items: Vec<TokenStream> = for_node.body.iter().map(expand_live_item).collect();
    quote! {
        for #pat in #iter {
            #(#body_items)*
        }
    }
}

fn expand_codegen_item(
    item: &RsxItem,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    target_vec: TokenStream,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    match item {
        RsxItem::Text(lit) => match parse_dioxus_format_str(lit, symbolic_locals)? {
            ParsedFormatStr::Plain(s) => Ok(quote! {
                #target_vec.push(#sb::storycore::RsxChild::Text(::std::string::String::from(#s)));
            }),
            ParsedFormatStr::VerbatimSymbolic(raw) => {
                let raw_lit = format!("{raw:?}");
                Ok(quote! {
                    #target_vec.push(#sb::storycore::RsxChild::Raw(::std::string::String::from(#raw_lit)));
                })
            }
            ParsedFormatStr::Dynamic { template, args } => Ok(quote! {
                #target_vec.push(#sb::storycore::RsxChild::Text(::std::format!(#template, #(#args),*)));
            }),
        },
        RsxItem::RawExpr(expr) => {
            let pretty = format!("{{{}}}", format_expr_pretty(expr));
            Ok(quote! {
                #target_vec.push(#sb::storycore::RsxChild::Raw(::std::string::String::from(#pretty)));
            })
        }
        RsxItem::Element(el) => {
            expand_codegen_element(el, sb, symbolic_locals, target_vec, include_styles)
        }
        RsxItem::If(if_node) => {
            expand_codegen_if(if_node, sb, symbolic_locals, target_vec, include_styles)
        }
        RsxItem::For(for_node) => {
            expand_codegen_for(for_node, sb, symbolic_locals, target_vec, include_styles)
        }
    }
}

fn expand_codegen_element(
    el: &RsxElement,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    target_vec: TokenStream,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    match el.mode {
        ElementMode::StageOnly => Ok(quote!()),
        ElementMode::Unwrap => {
            let mut stmts = Vec::new();
            for child in &el.children {
                stmts.push(expand_codegen_item(
                    child,
                    sb,
                    symbolic_locals,
                    target_vec.clone(),
                    include_styles,
                )?);
            }
            Ok(quote! { #(#stmts)* })
        }
        ElementMode::Normal => {
            let tag_name = el.tag.rsx_name();
            let mut prop_stmts = Vec::new();
            for prop in &el.props {
                prop_stmts.push(expand_codegen_prop(
                    prop,
                    sb,
                    symbolic_locals,
                    include_styles,
                )?);
            }
            let mut child_stmts = Vec::new();
            for child in &el.children {
                child_stmts.push(expand_codegen_item(
                    child,
                    sb,
                    symbolic_locals,
                    quote!(__story_children),
                    include_styles,
                )?);
            }
            Ok(quote! {
                {
                    let __story_built = {
                        let mut __story_node = #sb::storycore::RsxNode::el(#tag_name);
                        #(#prop_stmts)*
                        let mut __story_children: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                        #(#child_stmts)*
                        __story_node.extend_children(__story_children);
                        __story_node
                    };
                    #target_vec.push(#sb::storycore::RsxChild::Node(__story_built));
                }
            })
        }
    }
}

fn expand_codegen_prop(
    prop: &RsxProp,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    if prop.name.is_always_stripped() || (!include_styles && prop.name.is_style_attr()) {
        return Ok(quote!());
    }
    let key = prop.name.codegen_key();
    let val_expr = &prop.value;

    match &prop.mode {
        PropMode::StageOnly => Ok(quote!()),
        PropMode::Auto => {
            if let Expr::Lit(ExprLit {
                lit: Lit::Str(lit), ..
            }) = val_expr
            {
                return match parse_dioxus_format_str(lit, symbolic_locals)? {
                    ParsedFormatStr::Plain(s) => {
                        let escaped = format!("{s:?}");
                        Ok(quote! {
                            __story_node.push_prop(#key, #escaped);
                        })
                    }
                    ParsedFormatStr::VerbatimSymbolic(raw) => {
                        let raw_lit = format!("{raw:?}");
                        Ok(quote! {
                            __story_node.push_prop(#key, #raw_lit);
                        })
                    }
                    ParsedFormatStr::Dynamic { template, args } => Ok(quote! {
                        {
                            let __story_s = ::std::format!(#template, #(#args),*);
                            __story_node.push_prop(#key, #sb::storycore::escape_rsx_string_literal(&__story_s));
                        }
                    }),
                };
            }
            if include_styles && prop.name.is_style_attr() {
                if expr_references_any(val_expr, symbolic_locals) {
                    let pretty = format_expr_pretty(val_expr);
                    return Ok(quote! {
                        __story_node.push_prop(#key, #pretty);
                    });
                }
                return Ok(quote! {
                    {
                        let __story_val = #val_expr;
                        __story_node.push_prop(#key, #sb::storycore::ToRsxExpr::to_rsx_expr(&__story_val));
                    }
                });
            }
            let pretty = format_expr_pretty(val_expr);
            Ok(quote! {
                __story_node.push_prop(#key, #pretty);
            })
        }
        PropMode::Eval => {
            if expr_references_any(val_expr, symbolic_locals) {
                return Err(syn::Error::new_spanned(
                    val_expr,
                    "`#[story(eval)]` cannot reference symbolic `preamble` or preserved `for`-loop bindings; drop `#[story(eval)]` to emit the expression verbatim or annotate the `for` loop with `#[story(unroll)]`",
                ));
            }
            Ok(quote! {
                {
                    let __story_val = #val_expr;
                    __story_node.push_prop(#key, #sb::storycore::ToRsxExpr::to_rsx_expr(&__story_val));
                }
            })
        }
        PropMode::Default(def_expr) => {
            if expr_references_any(val_expr, symbolic_locals) {
                return Err(syn::Error::new_spanned(
                    val_expr,
                    "`#[story(default = ...)]` cannot reference symbolic `preamble` or preserved `for`-loop bindings; drop `#[story(default = ...)]` to emit the expression verbatim or annotate the `for` loop with `#[story(unroll)]`",
                ));
            }
            Ok(quote! {
                {
                    let __story_val = #val_expr;
                    if __story_include_defaults
                        || !#sb::storycore::RsxDefaultEq::is_rsx_default(&__story_val, &(#def_expr))
                    {
                        __story_node.push_prop(#key, #sb::storycore::ToRsxExpr::to_rsx_expr(&__story_val));
                    }
                }
            })
        }
        PropMode::Code(code_expr) => Ok(quote! {
            __story_node.push_prop(#key, ::std::string::String::from(#code_expr));
        }),
        PropMode::DefaultIf { cond, mode } => {
            let emit = match mode {
                DefaultIfMode::Verbatim => {
                    let pretty = format_expr_pretty(val_expr);
                    quote! { __story_node.push_prop(#key, #pretty); }
                }
                DefaultIfMode::Eval => quote! {
                    let __story_val = #val_expr;
                    __story_node.push_prop(#key, #sb::storycore::ToRsxExpr::to_rsx_expr(&__story_val));
                },
                DefaultIfMode::Code(code_expr) => quote! {
                    __story_node.push_prop(#key, ::std::string::String::from(#code_expr));
                },
            };
            Ok(quote! {
                if __story_include_defaults || !(#cond) {
                    #emit
                }
            })
        }
    }
}

fn expand_codegen_if(
    if_node: &RsxIf,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    target_vec: TokenStream,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    if if_node.mode == IfMode::StageOnly {
        return Ok(quote!());
    }
    if if_node.mode == IfMode::Preserve || expr_contains_let(&if_node.cond) {
        return expand_preserved_if(if_node, sb, symbolic_locals, target_vec, include_styles);
    }
    let cond = &if_node.cond;
    if expr_references_any(cond, symbolic_locals) {
        return Err(syn::Error::new_spanned(
            cond,
            "`if` condition in `story_rsx!` cannot reference symbolic `preamble`, `items`, or preserved `for`/`if let` bindings; annotate the `if` with `#[story(preserve)]` or `#[story(stage)]`, or annotate an enclosing `for` loop with `#[story(unroll)]`",
        ));
    }
    let mut then_stmts = Vec::new();
    for item in &if_node.then_branch {
        then_stmts.push(expand_codegen_item(
            item,
            sb,
            symbolic_locals,
            target_vec.clone(),
            include_styles,
        )?);
    }
    let else_part = match &if_node.else_branch {
        None => quote!(),
        Some(RsxElse::ElseIf(next)) => {
            let next_ts =
                expand_codegen_if(next, sb, symbolic_locals, target_vec, include_styles)?;
            quote!(else #next_ts)
        }
        Some(RsxElse::Else(items)) => {
            let mut else_stmts = Vec::new();
            for item in items {
                else_stmts.push(expand_codegen_item(
                    item,
                    sb,
                    symbolic_locals,
                    target_vec.clone(),
                    include_styles,
                )?);
            }
            quote!(else { #(#else_stmts)* })
        }
    };
    Ok(quote! {
        if #cond {
            #(#then_stmts)*
        } #else_part
    })
}

fn expand_preserved_if(
    if_node: &RsxIf,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    target_vec: TokenStream,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    let header = format_if_header_pretty(&if_node.cond);
    let mut then_symbolic = symbolic_locals.clone();
    collect_if_cond_bindings(&if_node.cond, &mut then_symbolic);

    let mut then_stmts = Vec::new();
    for item in &if_node.then_branch {
        then_stmts.push(expand_codegen_item(
            item,
            sb,
            &then_symbolic,
            quote!(__story_if_then),
            include_styles,
        )?);
    }

    let else_expr = expand_preserved_else(
        if_node.else_branch.as_ref(),
        sb,
        symbolic_locals,
        include_styles,
    )?;

    Ok(quote! {
        {
            let __story_if_built = {
                let mut __story_if_then: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                #(#then_stmts)*
                #sb::storycore::RsxChild::If {
                    header: ::std::string::String::from(#header),
                    then_body: __story_if_then,
                    else_branch: #else_expr,
                }
            };
            #target_vec.push(__story_if_built);
        }
    })
}

fn expand_preserved_else(
    else_branch: Option<&RsxElse>,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    match else_branch {
        None => Ok(quote!(::core::option::Option::None)),
        Some(RsxElse::Else(items)) => {
            let mut else_stmts = Vec::new();
            for item in items {
                else_stmts.push(expand_codegen_item(
                    item,
                    sb,
                    symbolic_locals,
                    quote!(__story_if_else),
                    include_styles,
                )?);
            }
            Ok(quote! {
                ::core::option::Option::Some(::std::boxed::Box::new(
                    #sb::storycore::RsxElseBranch::Else({
                        let mut __story_if_else: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                        #(#else_stmts)*
                        __story_if_else
                    })
                ))
            })
        }
        Some(RsxElse::ElseIf(next)) => {
            let header = format_if_header_pretty(&next.cond);
            let mut then_symbolic = symbolic_locals.clone();
            collect_if_cond_bindings(&next.cond, &mut then_symbolic);

            let mut then_stmts = Vec::new();
            for item in &next.then_branch {
                then_stmts.push(expand_codegen_item(
                    item,
                    sb,
                    &then_symbolic,
                    quote!(__story_if_then),
                    include_styles,
                )?);
            }
            let nested_else = expand_preserved_else(
                next.else_branch.as_ref(),
                sb,
                symbolic_locals,
                include_styles,
            )?;
            Ok(quote! {
                ::core::option::Option::Some(::std::boxed::Box::new(
                    #sb::storycore::RsxElseBranch::ElseIf {
                        header: ::std::string::String::from(#header),
                        then_body: {
                            let mut __story_if_then: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                            #(#then_stmts)*
                            __story_if_then
                        },
                        else_branch: #nested_else,
                    }
                ))
            })
        }
    }
}

fn expand_codegen_for(
    for_node: &RsxFor,
    sb: &Path,
    symbolic_locals: &BTreeSet<String>,
    target_vec: TokenStream,
    include_styles: bool,
) -> syn::Result<TokenStream> {
    match for_node.mode {
        ForMode::StageOnly => Ok(quote!()),
        ForMode::Unroll => {
            let pat = &for_node.pat;
            let iter = &for_node.iter;
            let mut body_stmts = Vec::new();
            for item in &for_node.body {
                body_stmts.push(expand_codegen_item(
                    item,
                    sb,
                    symbolic_locals,
                    target_vec.clone(),
                    include_styles,
                )?);
            }
            Ok(quote! {
                for #pat in #iter {
                    #(#body_stmts)*
                }
            })
        }
        ForMode::Preserve => {
            let header = format_for_header_pretty(&for_node.pat, &for_node.iter);
            let mut child_symbolic = symbolic_locals.clone();
            collect_pat_idents(&for_node.pat, &mut child_symbolic);
            let mut body_stmts = Vec::new();
            for item in &for_node.body {
                body_stmts.push(expand_codegen_item(
                    item,
                    sb,
                    &child_symbolic,
                    quote!(__story_for_body),
                    include_styles,
                )?);
            }
            Ok(quote! {
                {
                    let __story_for_built = {
                        let mut __story_for_body: ::std::vec::Vec<#sb::storycore::RsxChild> = ::std::vec::Vec::new();
                        #(#body_stmts)*
                        #sb::storycore::RsxChild::For {
                            header: ::std::string::String::from(#header),
                            body: __story_for_body,
                        }
                    };
                    #target_vec.push(__story_for_built);
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn rejects_eval_and_default_props_referencing_preserved_for_or_preamble_bindings() {
        let eval_input: StoryRsxInput = syn::parse2(quote! {
            state: |s: &S, _ctx|
            preamble: {
                const ITEMS: &[(&str, &str)] = &[("a", "Alpha")];
            },
            rsx: {
                ul {
                    for (value, label) in ITEMS {
                        li {
                            #[story(eval)]
                            "data-val": *value,
                            "{label}"
                        }
                    }
                }
            }
        })
        .unwrap();
        let err = expand_story_rsx(eval_input).unwrap_err().to_string();
        assert!(err.contains("#[story(eval)]"), "{err}");
        assert!(err.contains("#[story(unroll)]"), "{err}");

        let default_input: StoryRsxInput = syn::parse2(quote! {
            state: |s: &S, _ctx|
            preamble: {
                const ITEMS: &[(&str, bool)] = &[("a", false)];
            },
            rsx: {
                ul {
                    for (value, disabled) in ITEMS {
                        li {
                            #[story(default = false)]
                            "data-disabled": *disabled,
                            "{value}"
                        }
                    }
                }
            }
        })
        .unwrap();
        let err = expand_story_rsx(default_input).unwrap_err().to_string();
        assert!(err.contains("#[story(default = ...)]"), "{err}");
        assert!(err.contains("#[story(unroll)]"), "{err}");
    }

    #[test]
    fn rejects_if_condition_referencing_preserved_for_or_preamble_bindings() {
        let if_input: StoryRsxInput = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                ul {
                    for idx in 0..3 {
                        if idx == 1 {
                            li { "{idx}" }
                        }
                    }
                }
            }
        })
        .unwrap();
        let err = expand_story_rsx(if_input).unwrap_err().to_string();
        assert!(err.contains("`if` condition"), "{err}");
        assert!(err.contains("#[story(preserve)]"), "{err}");
        assert!(err.contains("#[story(unroll)]"), "{err}");
    }

    #[test]
    fn preserves_if_let_and_explicit_story_preserve_if_into_rsx_child_if() {
        let let_input: StoryRsxInput = syn::parse2(quote! {
            state: |s: &S, _ctx|
            preamble: {
                let opt = Some("saved");
            },
            rsx: {
                if let Some(x) = opt {
                    span { "{x}" }
                } else {
                    span { "empty" }
                }
            }
        })
        .unwrap();
        let expanded = expand_story_rsx(let_input).unwrap().to_string();
        assert!(expanded.contains("RsxChild :: If"), "{expanded}");
        assert!(expanded.contains("if let Some(x) = opt"), "{expanded}");
        assert!(expanded.contains("RsxElseBranch :: Else"), "{expanded}");

        let preserve_input: StoryRsxInput = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                for idx in 0..3 {
                    #[story(preserve)]
                    if idx == 1 {
                        li { "{idx}" }
                    }
                }
            }
        })
        .unwrap();
        let expanded_preserve = expand_story_rsx(preserve_input).unwrap().to_string();
        assert!(expanded_preserve.contains("RsxChild :: If"), "{expanded_preserve}");
        assert!(expanded_preserve.contains("if idx == 1"), "{expanded_preserve}");
    }
}
