use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Block, Expr, Ident, Item, LitStr, Pat, Path, Stmt, Token, Type, braced, bracketed,
};

pub(crate) struct StoryRsxInput {
    pub state_ident: Ident,
    pub state_ty: Type,
    pub ctx_ident: Ident,
    pub imports: Vec<LitStr>,
    pub items: Vec<Item>,
    pub setup: Vec<Stmt>,
    pub preamble: Vec<Stmt>,
    pub stage_setup: Vec<Stmt>,
    pub rsx: Vec<RsxItem>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ElementMode {
    Normal,
    StageOnly,
    Unwrap,
}

pub(crate) enum ElementTag {
    /// Standard or custom dashed HTML tag (e.g. `div`, `my-widget`).
    Html {
        first: Ident,
        rest: Vec<Ident>,
    },
    /// Component path with optional turbofish (e.g. `Button`, `Drawer::Provider`, `Foo::<T>`).
    Path(Path),
}

impl ElementTag {
    pub fn rsx_name(&self) -> String {
        match self {
            Self::Html { first, rest } => {
                let mut out = first.to_string();
                for seg in rest {
                    out.push('-');
                    out.push_str(&seg.to_string());
                }
                out
            }
            Self::Path(path) => {
                let mut out = String::new();
                if path.leading_colon.is_some() {
                    out.push_str("::");
                }
                for (idx, seg) in path.segments.iter().enumerate() {
                    if idx > 0 {
                        out.push_str("::");
                    }
                    out.push_str(&seg.ident.to_string());
                    if !seg.arguments.is_empty() {
                        let args = &seg.arguments;
                        let rendered = crate::format::format_path_args_pretty(args);
                        out.push_str(&rendered);
                    }
                }
                out
            }
        }
    }

    pub fn live_tokens(&self) -> TokenStream {
        match self {
            Self::Html { first, rest } => {
                quote!(#first #(- #rest)*)
            }
            Self::Path(path) => quote!(#path),
        }
    }
}

pub(crate) enum PropName {
    Ident(Ident),
    Quoted(LitStr),
}

impl PropName {
    pub fn is_always_stripped(&self) -> bool {
        match self {
            Self::Ident(ident) => ident == "key",
            Self::Quoted(lit) => lit.value() == "key",
        }
    }

    pub fn is_style_attr(&self) -> bool {
        match self {
            Self::Ident(ident) => matches!(ident.to_string().as_str(), "class" | "style"),
            Self::Quoted(lit) => matches!(lit.value().as_str(), "class" | "style"),
        }
    }

    pub fn codegen_key(&self) -> String {
        match self {
            Self::Ident(ident) => ident.to_string(),
            Self::Quoted(lit) => format!("{:?}", lit.value()),
        }
    }

    pub fn live_tokens(&self) -> TokenStream {
        match self {
            Self::Ident(ident) => quote!(#ident),
            Self::Quoted(lit) => quote!(#lit),
        }
    }
}

pub(crate) enum DefaultIfMode {
    Verbatim,
    Eval,
    Code(Box<Expr>),
}

pub(crate) enum PropMode {
    /// Verbatim pretty-printed expression (or Dioxus formatted LitStr evaluation).
    Auto,
    /// Render on live stage only; omit from codegen.
    StageOnly,
    /// Evaluate expression at codegen time via `ToRsxExpr`.
    Eval,
    /// Elide when `RsxDefaultEq::is_rsx_default(&val, &default) && !include_defaults`, else `ToRsxExpr`.
    Default(Box<Expr>),
    /// Emit `String::from(expr)` as raw RSX prop value.
    Code(Box<Expr>),
    /// Elide when `cond && !include_defaults`, else emit per `mode`.
    DefaultIf {
        cond: Box<Expr>,
        mode: DefaultIfMode,
    },
}

pub(crate) struct RsxProp {
    pub mode: PropMode,
    pub name: PropName,
    pub value: Expr,
    pub shorthand: bool,
}

pub(crate) struct RsxElement {
    pub mode: ElementMode,
    pub tag: ElementTag,
    pub props: Vec<RsxProp>,
    pub children: Vec<RsxItem>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IfMode {
    Eval,
    Preserve,
    StageOnly,
}

pub(crate) struct RsxIf {
    pub mode: IfMode,
    pub cond: Expr,
    pub then_branch: Vec<RsxItem>,
    pub else_branch: Option<RsxElse>,
}

pub(crate) enum RsxElse {
    ElseIf(Box<RsxIf>),
    Else(Vec<RsxItem>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ForMode {
    Preserve,
    Unroll,
    StageOnly,
}

pub(crate) struct RsxFor {
    pub mode: ForMode,
    pub pat: Pat,
    pub iter: Expr,
    pub body: Vec<RsxItem>,
}

pub(crate) enum RsxItem {
    Element(Box<RsxElement>),
    Text(LitStr),
    If(Box<RsxIf>),
    For(Box<RsxFor>),
    RawExpr(Box<Expr>),
}

impl Parse for StoryRsxInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        // state: |state: &StateTy, ctx|
        let state_kw: Ident = input.parse()?;
        if state_kw != "state" {
            return Err(syn::Error::new_spanned(
                state_kw,
                "expected `state: |state: &StateType, ctx|` as first section of `story_rsx!`",
            ));
        }
        input.parse::<Token![:]>()?;
        input.parse::<Token![|]>()?;

        let state_ident: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let raw_state_ty: Type = input.parse()?;
        let state_ty = match raw_state_ty {
            Type::Reference(ty_ref) => *ty_ref.elem,
            other => {
                return Err(syn::Error::new_spanned(
                    other,
                    "expected reference state type `&YourStoryState`",
                ));
            }
        };
        input.parse::<Token![,]>()?;
        let ctx_ident: Ident = input.parse()?;
        if input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            let _ctx_ty: Type = input.parse()?;
        }
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        input.parse::<Token![|]>()?;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }

        let mut imports: Option<Vec<LitStr>> = None;
        let mut items: Option<Vec<Item>> = None;
        let mut setup: Option<Vec<Stmt>> = None;
        let mut preamble: Option<Vec<Stmt>> = None;
        let mut stage_setup: Option<Vec<Stmt>> = None;
        let mut rsx: Option<Vec<RsxItem>> = None;

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            match key.to_string().as_str() {
                "imports" => {
                    if imports.is_some() {
                        return Err(syn::Error::new_spanned(key, "duplicate `imports:` section"));
                    }
                    let content;
                    bracketed!(content in input);
                    let list: Punctuated<LitStr, Token![,]> =
                        content.parse_terminated(Parse::parse, Token![,])?;
                    imports = Some(list.into_iter().collect());
                }
                "items" => {
                    if items.is_some() {
                        return Err(syn::Error::new_spanned(key, "duplicate `items:` section"));
                    }
                    let content;
                    braced!(content in input);
                    let mut parsed_items = Vec::new();
                    while !content.is_empty() {
                        parsed_items.push(content.parse::<Item>()?);
                    }
                    items = Some(parsed_items);
                }
                "setup" => {
                    if setup.is_some() {
                        return Err(syn::Error::new_spanned(key, "duplicate `setup:` section"));
                    }
                    let block: Block = input.parse()?;
                    setup = Some(block.stmts);
                }
                "preamble" => {
                    if preamble.is_some() {
                        return Err(syn::Error::new_spanned(key, "duplicate `preamble:` section"));
                    }
                    let block: Block = input.parse()?;
                    preamble = Some(block.stmts);
                }
                "stage_setup" => {
                    if stage_setup.is_some() {
                        return Err(syn::Error::new_spanned(
                            key,
                            "duplicate `stage_setup:` section",
                        ));
                    }
                    let block: Block = input.parse()?;
                    stage_setup = Some(block.stmts);
                }
                "rsx" => {
                    if rsx.is_some() {
                        return Err(syn::Error::new_spanned(key, "duplicate `rsx:` section"));
                    }
                    let content;
                    braced!(content in input);
                    rsx = Some(parse_rsx_items(&content)?);
                }
                other => {
                    return Err(syn::Error::new_spanned(
                        key,
                        format!(
                            "unknown `story_rsx!` section `{other}`; expected `imports`, `items`, `setup`, `preamble`, `stage_setup`, or `rsx`"
                        ),
                    ));
                }
            }
            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        let rsx = rsx.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing required `rsx: { ... }` section in `story_rsx!`",
            )
        })?;

        Ok(Self {
            state_ident,
            state_ty,
            ctx_ident,
            imports: imports.unwrap_or_default(),
            items: items.unwrap_or_default(),
            setup: setup.unwrap_or_default(),
            preamble: preamble.unwrap_or_default(),
            stage_setup: stage_setup.unwrap_or_default(),
            rsx,
        })
    }
}

fn parse_element_attrs(attrs: &[Attribute]) -> syn::Result<ElementMode> {
    let mut mode: Option<ElementMode> = None;
    for attr in attrs {
        if !attr.path().is_ident("story") {
            return Err(syn::Error::new_spanned(
                attr,
                "unsupported attribute inside `story_rsx!`; expected `#[story(stage)]` or `#[story(unwrap)]`",
            ));
        }
        attr.parse_nested_meta(|meta| {
            let next = if meta.path.is_ident("stage") {
                ElementMode::StageOnly
            } else if meta.path.is_ident("unwrap") {
                ElementMode::Unwrap
            } else {
                return Err(meta.error(
                    "unsupported element `#[story(...)]` option; expected `stage` or `unwrap`",
                ));
            };
            if mode.is_some() {
                return Err(meta.error(
                    "conflicting or duplicate element `#[story(...)]` options; specify at most one of `stage` or `unwrap`",
                ));
            }
            mode = Some(next);
            Ok(())
        })?;
    }
    Ok(mode.unwrap_or(ElementMode::Normal))
}

fn parse_for_attrs(attrs: &[Attribute]) -> syn::Result<ForMode> {
    let mut mode: Option<ForMode> = None;
    for attr in attrs {
        if !attr.path().is_ident("story") {
            return Err(syn::Error::new_spanned(
                attr,
                "unsupported attribute on `for`; expected `#[story(stage)]` or `#[story(unroll)]`",
            ));
        }
        attr.parse_nested_meta(|meta| {
            let next = if meta.path.is_ident("stage") {
                ForMode::StageOnly
            } else if meta.path.is_ident("unroll") {
                ForMode::Unroll
            } else if meta.path.is_ident("unwrap") {
                return Err(meta.error(
                    "`#[story(unwrap)]` is only valid on elements, not on `for` blocks",
                ));
            } else {
                return Err(meta.error(
                    "unsupported `#[story(...)]` option on `for`; expected `stage` or `unroll`",
                ));
            };
            if mode.is_some() {
                return Err(meta.error(
                    "conflicting or duplicate `for` `#[story(...)]` options; specify at most one of `stage` or `unroll`",
                ));
            }
            mode = Some(next);
            Ok(())
        })?;
    }
    Ok(mode.unwrap_or(ForMode::Preserve))
}

fn parse_if_attrs(attrs: &[Attribute]) -> syn::Result<IfMode> {
    let mut mode: Option<IfMode> = None;
    for attr in attrs {
        if !attr.path().is_ident("story") {
            return Err(syn::Error::new_spanned(
                attr,
                "unsupported attribute on `if`; expected `#[story(stage)]` or `#[story(preserve)]`",
            ));
        }
        attr.parse_nested_meta(|meta| {
            let next = if meta.path.is_ident("stage") {
                IfMode::StageOnly
            } else if meta.path.is_ident("preserve") {
                IfMode::Preserve
            } else if meta.path.is_ident("unwrap") {
                return Err(meta.error(
                    "`#[story(unwrap)]` is only valid on elements, not on `if` blocks",
                ));
            } else {
                return Err(meta.error(
                    "unsupported `#[story(...)]` option on `if`; expected `stage` or `preserve`",
                ));
            };
            if mode.is_some() {
                return Err(meta.error(
                    "conflicting or duplicate `if` `#[story(...)]` options; specify at most one of `stage` or `preserve`",
                ));
            }
            mode = Some(next);
            Ok(())
        })?;
    }
    Ok(mode.unwrap_or(IfMode::Eval))
}

fn parse_prop_attrs(attrs: &[Attribute]) -> syn::Result<PropMode> {
    let mut stage = false;
    let mut eval = false;
    let mut default_expr: Option<Expr> = None;
    let mut default_if_expr: Option<Expr> = None;
    let mut code_expr: Option<Expr> = None;

    for attr in attrs {
        if !attr.path().is_ident("story") {
            return Err(syn::Error::new_spanned(
                attr,
                "unsupported prop attribute inside `story_rsx!`; expected `#[story(...)]`",
            ));
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("stage") {
                if stage {
                    return Err(meta.error("duplicate `stage` option"));
                }
                stage = true;
            } else if meta.path.is_ident("eval") {
                if eval {
                    return Err(meta.error("duplicate `eval` option"));
                }
                eval = true;
            } else if meta.path.is_ident("default") {
                if default_expr.is_some() {
                    return Err(meta.error("duplicate `default` option"));
                }
                default_expr = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("default_if") {
                if default_if_expr.is_some() {
                    return Err(meta.error("duplicate `default_if` option"));
                }
                default_if_expr = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("code") {
                if code_expr.is_some() {
                    return Err(meta.error("duplicate `code` option"));
                }
                code_expr = Some(meta.value()?.parse()?);
            } else {
                return Err(meta.error(
                    "unsupported prop `#[story(...)]` option; expected `stage`, `eval`, `default = ...`, `default_if = ...`, or `code = ...`",
                ));
            }
            Ok(())
        })?;
    }

    let err_span = attrs
        .first()
        .map(|a| a.pound_token.span)
        .unwrap_or_else(Span::call_site);

    if stage {
        if eval || default_expr.is_some() || default_if_expr.is_some() || code_expr.is_some() {
            return Err(syn::Error::new(
                err_span,
                "`#[story(stage)]` cannot be combined with `eval`, `default`, `default_if`, or `code`",
            ));
        }
        return Ok(PropMode::StageOnly);
    }

    if let Some(def) = default_expr {
        if eval || default_if_expr.is_some() || code_expr.is_some() {
            return Err(syn::Error::new(
                err_span,
                "`#[story(default = ...)]` cannot be combined with `eval`, `default_if`, or `code`",
            ));
        }
        return Ok(PropMode::Default(Box::new(def)));
    }

    if eval && code_expr.is_some() {
        return Err(syn::Error::new(
            err_span,
            "`eval` and `code = ...` are mutually exclusive on a prop",
        ));
    }

    if let Some(cond) = default_if_expr {
        let mode = if let Some(code) = code_expr {
            DefaultIfMode::Code(Box::new(code))
        } else if eval {
            DefaultIfMode::Eval
        } else {
            DefaultIfMode::Verbatim
        };
        return Ok(PropMode::DefaultIf {
            cond: Box::new(cond),
            mode,
        });
    }

    if let Some(code) = code_expr {
        return Ok(PropMode::Code(Box::new(code)));
    }

    if eval {
        return Ok(PropMode::Eval);
    }

    Ok(PropMode::Auto)
}

fn peek_is_prop(input: ParseStream<'_>) -> bool {
    let fork = input.fork();
    if fork.call(Attribute::parse_outer).is_err() {
        return false;
    }
    if fork.peek(LitStr) {
        let _: syn::Result<LitStr> = fork.parse();
        return fork.peek(Token![:]);
    }
    if fork.peek(Ident::peek_any) {
        let Ok(ident) = fork.call(Ident::parse_any) else {
            return false;
        };
        // `for:` or `r#type:` or `disabled:` (not `Drawer::Title` which has `::`)
        if fork.peek(Token![:]) && !fork.peek(Token![::]) {
            return true;
        }
        // Shorthand prop: `disabled,` or `disabled` at end of block (excluding `if`/`for`)
        let s = ident.to_string();
        if s != "if" && s != "for" && (fork.peek(Token![,]) || fork.is_empty()) {
            return true;
        }
    }
    false
}

fn parse_prop(input: ParseStream<'_>) -> syn::Result<RsxProp> {
    let attrs = input.call(Attribute::parse_outer)?;
    let mode = parse_prop_attrs(&attrs)?;

    if input.peek(LitStr) {
        let lit: LitStr = input.parse()?;
        input.parse::<Token![:]>()?;
        let value: Expr = input.parse()?;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        return Ok(RsxProp {
            mode,
            name: PropName::Quoted(lit),
            value,
            shorthand: false,
        });
    }

    let ident = input.call(Ident::parse_any)?;
    if input.peek(Token![:]) && !input.peek(Token![::]) {
        input.parse::<Token![:]>()?;
        let value: Expr = input.parse()?;
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        Ok(RsxProp {
            mode,
            name: PropName::Ident(ident),
            value,
            shorthand: false,
        })
    } else {
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        let value: Expr = syn::parse_quote!(#ident);
        Ok(RsxProp {
            mode,
            name: PropName::Ident(ident),
            value,
            shorthand: true,
        })
    }
}

fn parse_element_tag(input: ParseStream<'_>) -> syn::Result<ElementTag> {
    // Check for dashed HTML tag (`my-element`)
    let fork = input.fork();
    if fork.call(Ident::parse_any).is_ok() && fork.peek(Token![-]) {
        let first = input.call(Ident::parse_any)?;
        let mut rest = Vec::new();
        while input.peek(Token![-]) {
            input.parse::<Token![-]>()?;
            rest.push(input.call(Ident::parse_any)?);
        }
        return Ok(ElementTag::Html { first, rest });
    }

    let path: Path = input.parse()?;
    if path.leading_colon.is_none()
        && path.segments.len() == 1
        && path.segments[0].arguments.is_empty()
    {
        let seg_ident = path.segments[0].ident.clone();
        let name = seg_ident.to_string();
        if name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase())
        {
            return Ok(ElementTag::Html {
                first: seg_ident,
                rest: Vec::new(),
            });
        }
    }
    Ok(ElementTag::Path(path))
}

fn parse_rsx_items(input: ParseStream<'_>) -> syn::Result<Vec<RsxItem>> {
    let mut items = Vec::new();
    while !input.is_empty() {
        items.push(parse_rsx_item(input)?);
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
    }
    Ok(items)
}

fn parse_rsx_item(input: ParseStream<'_>) -> syn::Result<RsxItem> {
    let attrs = input.call(Attribute::parse_outer)?;

    if input.peek(LitStr) {
        if let Some(attr) = attrs.first() {
            return Err(syn::Error::new_spanned(
                attr,
                "attributes are not supported directly on text literals; wrap in an element if needed",
            ));
        }
        let lit: LitStr = input.parse()?;
        return Ok(RsxItem::Text(lit));
    }

    if input.peek(Token![if]) {
        let mode = parse_if_attrs(&attrs)?;
        return Ok(RsxItem::If(Box::new(parse_rsx_if(input, mode)?)));
    }

    if input.peek(Token![for]) {
        let mode = parse_for_attrs(&attrs)?;
        return Ok(RsxItem::For(Box::new(parse_rsx_for(input, mode)?)));
    }

    if input.peek(syn::token::Brace) {
        if let Some(attr) = attrs.first() {
            return Err(syn::Error::new_spanned(
                attr,
                "attributes are not supported on raw `{expr}` children",
            ));
        }
        let content;
        braced!(content in input);
        let expr: Expr = content.parse()?;
        return Ok(RsxItem::RawExpr(Box::new(expr)));
    }

    let mode = parse_element_attrs(&attrs)?;
    let tag = parse_element_tag(input)?;
    let body;
    braced!(body in input);

    let mut props = Vec::new();
    while !body.is_empty() && peek_is_prop(&body) {
        props.push(parse_prop(&body)?);
    }

    let children = parse_rsx_items(&body)?;

    Ok(RsxItem::Element(Box::new(RsxElement {
        mode,
        tag,
        props,
        children,
    })))
}

fn parse_rsx_if(input: ParseStream<'_>, mode: IfMode) -> syn::Result<RsxIf> {
    input.parse::<Token![if]>()?;
    let cond = Expr::parse_without_eager_brace(input)?;
    let then_content;
    braced!(then_content in input);
    let then_branch = parse_rsx_items(&then_content)?;

    let else_branch = if input.peek(Token![else]) {
        input.parse::<Token![else]>()?;
        if input.peek(Token![if]) {
            Some(RsxElse::ElseIf(Box::new(parse_rsx_if(input, mode)?)))
        } else {
            let else_content;
            braced!(else_content in input);
            Some(RsxElse::Else(parse_rsx_items(&else_content)?))
        }
    } else {
        None
    };

    Ok(RsxIf {
        mode,
        cond,
        then_branch,
        else_branch,
    })
}

fn parse_rsx_for(input: ParseStream<'_>, mode: ForMode) -> syn::Result<RsxFor> {
    input.parse::<Token![for]>()?;
    let pat = Pat::parse_multi_with_leading_vert(input)?;
    input.parse::<Token![in]>()?;
    let iter = Expr::parse_without_eager_brace(input)?;
    let body_content;
    braced!(body_content in input);
    let body = parse_rsx_items(&body_content)?;
    Ok(RsxFor {
        mode,
        pat,
        iter,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn rejects_invalid_and_conflicting_story_annotations() {
        let bad_el: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                #[story(stage, unwrap)]
                div {}
            }
        });
        assert!(bad_el.err().unwrap().to_string().contains("conflicting"));

        let unwrap_if: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                #[story(unwrap)]
                if s.ok {
                    div {}
                }
            }
        });
        assert!(
            unwrap_if
                .err()
                .unwrap()
                .to_string()
                .contains("only valid on elements")
        );

        let unwrap_for: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                #[story(unwrap)]
                for x in items {
                    div {}
                }
            }
        });
        assert!(
            unwrap_for
                .err()
                .unwrap()
                .to_string()
                .contains("only valid on elements")
        );

        let conflict_prop: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                Button {
                    #[story(stage, default = false)]
                    disabled: s.disabled,
                }
            }
        });
        assert!(
            conflict_prop
                .err()
                .unwrap()
                .to_string()
                .contains("cannot be combined")
        );

        let unknown_opt: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                Button {
                    #[story(bogus)]
                    disabled: s.disabled,
                }
            }
        });
        assert!(
            unknown_opt
                .err()
                .unwrap()
                .to_string()
                .contains("unsupported prop")
        );
    }

    #[test]
    fn distinguishes_for_attribute_from_for_loop_and_preserves_raw_and_quoted_props() {
        let parsed: StoryRsxInput = parse_quote! {
            state: |s: &S, _ctx|
            rsx: {
                label {
                    for: "email",
                    r#type: "button",
                    "aria-hidden": "true",
                    for (v, l) in ITEMS {
                        Select::Item {
                            value: *v,
                            Select::ItemText { "{l}" }
                        }
                    }
                }
            }
        };
        assert_eq!(parsed.rsx.len(), 1);
        let RsxItem::Element(el) = &parsed.rsx[0] else {
            panic!("expected element");
        };
        assert_eq!(el.props.len(), 3);
        assert_eq!(el.props[0].name.codegen_key(), "for");
        assert_eq!(el.props[1].name.codegen_key(), "r#type");
        assert_eq!(el.props[2].name.codegen_key(), "\"aria-hidden\"");
        assert_eq!(el.children.len(), 1);
        assert!(matches!(el.children[0], RsxItem::For(_)));
    }

    #[test]
    fn parses_for_modes_preserve_unroll_stage_and_rejects_conflicts() {
        let parsed: StoryRsxInput = parse_quote! {
            state: |s: &S, _ctx|
            rsx: {
                for a in A { div {} }
                #[story(unroll)]
                for b in B { div {} }
                #[story(stage)]
                for c in C { div {} }
            }
        };
        assert_eq!(parsed.rsx.len(), 3);
        let RsxItem::For(f0) = &parsed.rsx[0] else {
            panic!("expected for");
        };
        let RsxItem::For(f1) = &parsed.rsx[1] else {
            panic!("expected for");
        };
        let RsxItem::For(f2) = &parsed.rsx[2] else {
            panic!("expected for");
        };
        assert_eq!(f0.mode, ForMode::Preserve);
        assert_eq!(f1.mode, ForMode::Unroll);
        assert_eq!(f2.mode, ForMode::StageOnly);

        let conflict: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                #[story(stage, unroll)]
                for x in X { div {} }
            }
        });
        assert!(conflict.err().unwrap().to_string().contains("conflicting"));
    }

    #[test]
    fn parses_items_section_and_if_modes_and_rejects_conflicts() {
        let parsed: StoryRsxInput = parse_quote! {
            state: |s: &S, _ctx|
            items: {
                #[derive(Clone)]
                struct Row { id: usize }
                fn label(r: &Row) -> usize { r.id }
            },
            rsx: {
                if s.show { div {} }
                #[story(preserve)]
                if idx == 1 { div {} }
                #[story(stage)]
                if s.debug { div {} }
            }
        };
        assert_eq!(parsed.items.len(), 2);
        assert_eq!(parsed.rsx.len(), 3);
        let RsxItem::If(i0) = &parsed.rsx[0] else { panic!("expected if") };
        let RsxItem::If(i1) = &parsed.rsx[1] else { panic!("expected if") };
        let RsxItem::If(i2) = &parsed.rsx[2] else { panic!("expected if") };
        assert_eq!(i0.mode, IfMode::Eval);
        assert_eq!(i1.mode, IfMode::Preserve);
        assert_eq!(i2.mode, IfMode::StageOnly);

        let conflict: syn::Result<StoryRsxInput> = syn::parse2(quote! {
            state: |s: &S, _ctx|
            rsx: {
                #[story(stage, preserve)]
                if s.show { div {} }
            }
        });
        assert!(conflict.err().unwrap().to_string().contains("conflicting"));
    }
}
