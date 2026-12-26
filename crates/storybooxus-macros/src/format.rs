use std::collections::BTreeSet;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::quote;
use syn::{Expr, Item, LitStr, Pat, PathArguments, Stmt, parse_quote};

/// Formats a `syn::Expr` with `prettyplease` (rustfmt-style spacing and line breaks).
pub(crate) fn format_expr_pretty(expr: &Expr) -> String {
    let file: syn::File = parse_quote! {
        fn __story_rsx_fmt() {
            #expr
        }
    };
    strip_wrapper_fn(&prettyplease::unparse(&file))
}

/// Formats a `syn::Stmt` (e.g. a `preamble` `let` binding) with `prettyplease`.
pub(crate) fn format_stmt_pretty(stmt: &Stmt) -> String {
    let file: syn::File = parse_quote! {
        fn __story_rsx_fmt() {
            #stmt
        }
    };
    strip_wrapper_fn(&prettyplease::unparse(&file))
}

/// Formats a top-level `syn::Item` (from `items: { ... }`) with `prettyplease`.
pub(crate) fn format_item_pretty(item: &Item) -> String {
    let file = syn::File {
        shebang: None,
        attrs: Vec::new(),
        items: vec![item.clone()],
    };
    prettyplease::unparse(&file).trim().to_string()
}

/// Formats an `if <cond>` header (including `if let Pat = expr`) with `prettyplease`,
/// stripping the wrapper fn and trailing ` {}`.
pub(crate) fn format_if_header_pretty(cond: &Expr) -> String {
    let file: syn::File = parse_quote! {
        fn __story_rsx_fmt() {
            if #cond {}
        }
    };
    let rendered = strip_wrapper_fn(&prettyplease::unparse(&file));
    rendered
        .trim_end()
        .strip_suffix("{}")
        .unwrap_or(&rendered)
        .trim_end()
        .to_string()
}

/// Formats a `for pat in iter` header with `prettyplease`, stripping the wrapper fn and trailing ` {}`.
pub(crate) fn format_for_header_pretty(pat: &Pat, iter: &Expr) -> String {
    let file: syn::File = parse_quote! {
        fn __story_rsx_fmt() {
            for #pat in #iter {}
        }
    };
    let rendered = strip_wrapper_fn(&prettyplease::unparse(&file));
    rendered
        .trim_end()
        .strip_suffix("{}")
        .unwrap_or(&rendered)
        .trim_end()
        .to_string()
}

/// Formats component path generic arguments (`::<T>`) cleanly.
pub(crate) fn format_path_args_pretty(args: &PathArguments) -> String {
    let expr: Expr = parse_quote!(Dummy #args);
    let formatted = format_expr_pretty(&expr);
    formatted
        .strip_prefix("Dummy")
        .unwrap_or(&formatted)
        .to_string()
}

fn strip_wrapper_fn(rendered: &str) -> String {
    let trimmed = rendered.trim();
    let inner = trimmed
        .strip_prefix("fn __story_rsx_fmt() {")
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(trimmed)
        .trim_matches('\n');
    let lines: Vec<&str> = inner.lines().collect();
    if lines.is_empty() {
        return String::new();
    }
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start_matches(' ').len())
        .min()
        .unwrap_or(0);
    lines
        .into_iter()
        .map(|l| {
            if l.len() >= min_indent {
                &l[min_indent..]
            } else {
                l.trim_start()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn collect_item_ident(item: &Item, out: &mut BTreeSet<String>) {
    let ident = match item {
        Item::Const(c) => Some(&c.ident),
        Item::Static(s) => Some(&s.ident),
        Item::Fn(f) => Some(&f.sig.ident),
        Item::Struct(s) => Some(&s.ident),
        Item::Enum(e) => Some(&e.ident),
        Item::Type(t) => Some(&t.ident),
        _ => None,
    };
    if let Some(ident) = ident {
        let raw = ident.to_string();
        let name = raw.strip_prefix("r#").unwrap_or(&raw);
        if name != "_" {
            out.insert(name.to_string());
        }
    }
}

/// Recursively collects all identifiers bound by `let`, `const`, `static`, `fn`, `struct`,
/// `enum`, and `type` statements in `preamble`.
pub(crate) fn collect_preamble_bindings(stmts: &[Stmt]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for stmt in stmts {
        match stmt {
            Stmt::Local(local) => collect_pat_idents(&local.pat, &mut out),
            Stmt::Item(item) => collect_item_ident(item, &mut out),
            _ => {}
        }
    }
    out
}

/// Collects all top-level item identifiers declared in `items: { ... }`.
pub(crate) fn collect_item_bindings(items: &[Item]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for item in items {
        collect_item_ident(item, &mut out);
    }
    out
}

/// Returns `true` if an `if` condition is an `if let Pat = expr` (or a `&&` let-chain).
pub(crate) fn expr_contains_let(expr: &Expr) -> bool {
    match expr {
        Expr::Let(_) => true,
        Expr::Binary(bin) if matches!(bin.op, syn::BinOp::And(_)) => {
            expr_contains_let(&bin.left) || expr_contains_let(&bin.right)
        }
        Expr::Paren(p) => expr_contains_let(&p.expr),
        Expr::Group(g) => expr_contains_let(&g.expr),
        _ => false,
    }
}

/// Collects all pattern-bound identifiers introduced by `if let` / let-chain expressions.
pub(crate) fn collect_if_cond_bindings(expr: &Expr, out: &mut BTreeSet<String>) {
    match expr {
        Expr::Let(expr_let) => collect_pat_idents(&expr_let.pat, out),
        Expr::Binary(bin) if matches!(bin.op, syn::BinOp::And(_)) => {
            collect_if_cond_bindings(&bin.left, out);
            collect_if_cond_bindings(&bin.right, out);
        }
        Expr::Paren(p) => collect_if_cond_bindings(&p.expr, out),
        Expr::Group(g) => collect_if_cond_bindings(&g.expr, out),
        _ => {}
    }
}

pub(crate) fn collect_pat_idents(pat: &Pat, out: &mut BTreeSet<String>) {
    match pat {
        Pat::Ident(pi) => {
            let raw = pi.ident.to_string();
            let name = raw.strip_prefix("r#").unwrap_or(&raw);
            if name != "_" {
                out.insert(name.to_string());
            }
            if let Some((_, sub)) = &pi.subpat {
                collect_pat_idents(sub, out);
            }
        }
        Pat::Tuple(t) => {
            for elem in &t.elems {
                collect_pat_idents(elem, out);
            }
        }
        Pat::TupleStruct(ts) => {
            for elem in &ts.elems {
                collect_pat_idents(elem, out);
            }
        }
        Pat::Struct(st) => {
            for field in &st.fields {
                collect_pat_idents(&field.pat, out);
            }
        }
        Pat::Slice(sl) => {
            for elem in &sl.elems {
                collect_pat_idents(elem, out);
            }
        }
        Pat::Type(ty) => collect_pat_idents(&ty.pat, out),
        Pat::Reference(r) => collect_pat_idents(&r.pat, out),
        Pat::Paren(p) => collect_pat_idents(&p.pat, out),
        Pat::Or(o) => {
            for case in &o.cases {
                collect_pat_idents(case, out);
            }
        }
        _ => {}
    }
}

/// Returns `true` if `expr` references any identifier in `symbols` outside field/path tails.
pub(crate) fn expr_references_any(expr: &Expr, symbols: &BTreeSet<String>) -> bool {
    if symbols.is_empty() {
        return false;
    }
    tokens_reference_any(quote!(#expr), symbols)
}

fn tokens_reference_any(stream: TokenStream, symbols: &BTreeSet<String>) -> bool {
    let mut iter = stream.into_iter().peekable();
    let mut prev_is_dot = false;
    let mut prev_is_path_sep = false;

    while let Some(tt) = iter.next() {
        match tt {
            TokenTree::Group(g) => {
                if matches!(g.delimiter(), Delimiter::Parenthesis | Delimiter::Bracket | Delimiter::Brace | Delimiter::None)
                    && tokens_reference_any(g.stream(), symbols)
                {
                    return true;
                }
                prev_is_dot = false;
                prev_is_path_sep = false;
            }
            TokenTree::Ident(ident) => {
                let raw = ident.to_string();
                let name = raw.strip_prefix("r#").unwrap_or(&raw);
                if !prev_is_dot && !prev_is_path_sep && symbols.contains(name) {
                    return true;
                }
                prev_is_dot = false;
                prev_is_path_sep = false;
            }
            TokenTree::Punct(p) => {
                let ch = p.as_char();
                if ch == '.' {
                    prev_is_dot = true;
                    prev_is_path_sep = false;
                } else if ch == ':'
                    && matches!(iter.peek(), Some(TokenTree::Punct(next)) if next.as_char() == ':')
                {
                    let _ = iter.next();
                    prev_is_path_sep = true;
                    prev_is_dot = false;
                } else {
                    prev_is_dot = false;
                    prev_is_path_sep = false;
                }
            }
            TokenTree::Literal(_) => {
                prev_is_dot = false;
                prev_is_path_sep = false;
            }
        }
    }
    false
}

pub(crate) enum ParsedFormatStr {
    /// Static literal containing no `{expr}` interpolations (with `{{`/`}}` unescaped for plain text).
    Plain(String),
    /// Formatted literal referencing at least one symbolic `preamble` binding; emit verbatim `"..."`.
    VerbatimSymbolic(String),
    /// Dynamic Dioxus formatted literal lowered to `format!(template, args...)`.
    Dynamic { template: String, args: Vec<Expr> },
}

/// Parses a Dioxus RSX formatted string literal (supporting `"{state.label}"`, `"{a:02}"`,
/// and `{{`/`}}` escapes) for codegen lowering.
pub(crate) fn parse_dioxus_format_str(
    lit: &LitStr,
    symbolic_locals: &BTreeSet<String>,
) -> syn::Result<ParsedFormatStr> {
    let raw = lit.value();
    let bytes = raw.as_bytes();
    let len = bytes.len();

    let mut template = String::with_capacity(len);
    let mut plain = String::with_capacity(len);
    let mut args = Vec::new();
    let mut has_interp = false;
    let mut uses_symbolic = false;
    let mut i = 0;

    while i < len {
        let ch = raw[i..].chars().next().expect("valid utf8 boundary");
        if ch == '{' {
            if i + 1 < len && bytes[i + 1] == b'{' {
                template.push_str("{{");
                plain.push('{');
                i += 2;
                continue;
            }
            // Find matching `}` outside nested braces/strings.
            let start = i + 1;
            let mut depth = 1usize;
            let mut j = start;
            let mut in_str = false;
            while j < len && depth > 0 {
                let b = bytes[j];
                if in_str {
                    if b == b'\\' {
                        j = (j + 2).min(len);
                        continue;
                    }
                    if b == b'"' {
                        in_str = false;
                    }
                    j += 1;
                } else {
                    match b {
                        b'"' => {
                            in_str = true;
                            j += 1;
                        }
                        b'{' => {
                            depth += 1;
                            j += 1;
                        }
                        b'}' => {
                            depth -= 1;
                            if depth > 0 {
                                j += 1;
                            }
                        }
                        _ => j += 1,
                    }
                }
            }
            if depth != 0 {
                return Err(syn::Error::new_spanned(
                    lit,
                    "unclosed `{` in formatted string literal",
                ));
            }
            let inner = &raw[start..j];
            let (expr_part, fmt_spec) = split_format_spec(inner);
            let expr_trimmed = expr_part.trim();
            if expr_trimmed.is_empty() {
                return Err(syn::Error::new_spanned(
                    lit,
                    "empty `{}` placeholder in `story_rsx!` formatted string literal",
                ));
            }
            let expr: Expr = syn::parse_str(expr_trimmed).map_err(|e| {
                syn::Error::new_spanned(
                    lit,
                    format!("invalid interpolation expression `{expr_trimmed}` in formatted string: {e}"),
                )
            })?;
            has_interp = true;
            if expr_references_any(&expr, symbolic_locals) {
                uses_symbolic = true;
            }
            template.push('{');
            if let Some(spec) = fmt_spec {
                template.push(':');
                template.push_str(spec);
            }
            template.push('}');
            args.push(expr);
            i = j + 1;
            continue;
        }
        if ch == '}' {
            if i + 1 < len && bytes[i + 1] == b'}' {
                template.push_str("}}");
                plain.push('}');
                i += 2;
                continue;
            }
            return Err(syn::Error::new_spanned(
                lit,
                "unmatched `}` in formatted string literal",
            ));
        }
        template.push(ch);
        plain.push(ch);
        i += ch.len_utf8();
    }

    if !has_interp {
        Ok(ParsedFormatStr::Plain(plain))
    } else if uses_symbolic {
        Ok(ParsedFormatStr::VerbatimSymbolic(raw))
    } else {
        Ok(ParsedFormatStr::Dynamic { template, args })
    }
}

/// Splits `expr:fmt_spec` on a top-level single `:` (ignoring `::` and nested delimiters/strings).
fn split_format_spec(inner: &str) -> (&str, Option<&str>) {
    let bytes = inner.as_bytes();
    let len = bytes.len();
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut brace = 0usize;
    let mut in_str = false;
    let mut i = 0;

    while i < len {
        let b = bytes[i];
        if in_str {
            if b == b'\\' {
                i = (i + 2).min(len);
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b'{' => brace += 1,
            b'}' => brace = brace.saturating_sub(1),
            b':' if paren == 0 && bracket == 0 && brace == 0 => {
                if i + 1 < len && bytes[i + 1] == b':' {
                    i += 2;
                    continue;
                }
                return (&inner[..i], Some(&inner[i + 1..]));
            }
            _ => {}
        }
        i += 1;
    }

    (inner, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn pretty_formats_expressions_and_statements_cleanly() {
        let e1: Expr = parse_quote!(Select::Mode::Multiple);
        assert_eq!(format_expr_pretty(&e1), "Select::Mode::Multiple");

        let e2: Expr = parse_quote!(handle.clone());
        assert_eq!(format_expr_pretty(&e2), "handle.clone()");

        let e3: Expr = parse_quote!(Some(OverlayPayload::new_eq(String::from("Profile"))));
        assert_eq!(
            format_expr_pretty(&e3),
            "Some(OverlayPayload::new_eq(String::from(\"Profile\")))"
        );

        let stmt: Stmt = parse_quote!(let handle = Drawer::use_handle::<String>(););
        assert_eq!(
            format_stmt_pretty(&stmt),
            "let handle = Drawer::use_handle::<String>();"
        );
    }

    #[test]
    fn parses_dioxus_format_strings_escapes_and_symbolic_locals() {
        let mut syms = BTreeSet::new();
        syms.insert(String::from("active_payload"));

        let lit_plain: LitStr = parse_quote!("Escaped {{braces}}");
        match parse_dioxus_format_str(&lit_plain, &syms).unwrap() {
            ParsedFormatStr::Plain(s) => assert_eq!(s, "Escaped {braces}"),
            _ => panic!("expected Plain"),
        }

        let lit_dyn: LitStr = parse_quote!("Hello {state.label} ({n:02})");
        match parse_dioxus_format_str(&lit_dyn, &syms).unwrap() {
            ParsedFormatStr::Dynamic { template, args } => {
                assert_eq!(template, "Hello {} ({:02})");
                assert_eq!(args.len(), 2);
                assert_eq!(format_expr_pretty(&args[0]), "state.label");
                assert_eq!(format_expr_pretty(&args[1]), "n");
            }
            _ => panic!("expected Dynamic"),
        }

        let lit_sym: LitStr = parse_quote!("{active_payload.len()}");
        match parse_dioxus_format_str(&lit_sym, &syms).unwrap() {
            ParsedFormatStr::VerbatimSymbolic(s) => assert_eq!(s, "{active_payload.len()}"),
            _ => panic!("expected VerbatimSymbolic"),
        }
    }

    #[test]
    fn collects_nested_preamble_bindings() {
        let stmts: Vec<Stmt> = vec![
            parse_quote!(let handle = Drawer::use_handle::<String>();),
            parse_quote!(let (a, ref b) = pair();),
            parse_quote!(const ITEMS: &[(&str, &str)] = &[("a", "Alpha")];),
            parse_quote!(static GLOBAL_COUNT: usize = 3;),
            parse_quote!(fn helper() -> usize { 1 }),
            parse_quote!(struct Row { id: usize }),
            parse_quote!(enum Status { Active }),
            parse_quote!(type RowId = usize;),
        ];
        let set = collect_preamble_bindings(&stmts);
        assert!(set.contains("handle"));
        assert!(set.contains("a"));
        assert!(set.contains("b"));
        assert!(set.contains("ITEMS"));
        assert!(set.contains("GLOBAL_COUNT"));
        assert!(set.contains("helper"));
        assert!(set.contains("Row"));
        assert!(set.contains("Status"));
        assert!(set.contains("RowId"));
    }

    #[test]
    fn collects_item_bindings_and_formats_items_and_if_headers() {
        let items: Vec<Item> = vec![
            parse_quote!(
                #[derive(Clone)]
                struct Payment {
                    id: usize,
                }
            ),
            parse_quote!(
                fn format_amount(cents: u32) -> String {
                    format!("${cents}")
                }
            ),
            parse_quote!(type Amount = u32;),
        ];
        let set = collect_item_bindings(&items);
        assert!(set.contains("Payment"));
        assert!(set.contains("format_amount"));
        assert!(set.contains("Amount"));

        let formatted = format_item_pretty(&items[0]);
        assert!(formatted.contains("#[derive(Clone)]"), "{formatted}");
        assert!(formatted.contains("struct Payment"), "{formatted}");

        let cond_let: Expr = parse_quote!(let Some(action) = last_action());
        assert!(expr_contains_let(&cond_let));
        assert_eq!(
            format_if_header_pretty(&cond_let),
            "if let Some(action) = last_action()"
        );
        let mut bound = BTreeSet::new();
        collect_if_cond_bindings(&cond_let, &mut bound);
        assert!(bound.contains("action"));

        let cond_bool: Expr = parse_quote!(idx == 1);
        assert!(!expr_contains_let(&cond_bool));
        assert_eq!(format_if_header_pretty(&cond_bool), "if idx == 1");
    }

    #[test]
    fn formats_for_header_pretty_cleanly() {
        let pat1: Pat = parse_quote!(idx);
        let iter1: Expr = parse_quote!(1..=100);
        assert_eq!(format_for_header_pretty(&pat1, &iter1), "for idx in 1..=100");

        let pat2: Pat = parse_quote!((value, label));
        let iter2: Expr = parse_quote!(ITEMS);
        assert_eq!(
            format_for_header_pretty(&pat2, &iter2),
            "for (value, label) in ITEMS"
        );
    }
}
