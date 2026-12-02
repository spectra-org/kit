//! `#[spectra_core::rt::test]` / `#[spectra_rt::test]`: turns `async fn` tests into plain
//! `#[test]`s that run on the spectra runtime. `#[test(paused)]` runs them on
//! the virtual clock (time jumps to the next timer whenever nothing can run).
//! Plain `proc_macro`, no syn: the item keeps its tokens (and spans); only
//! `async` goes and the body is wrapped.

use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

/// `#[spectra_core::rt::test]`: for crates on spectra-core.
#[proc_macro_attribute]
pub fn test(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand(attr, item, "::spectra_core::rt::__test")
}

/// `#[spectra_rt::test]`: for crates on the runtime alone (spectra-org/music).
#[proc_macro_attribute]
pub fn test_rt(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand(attr, item, "::spectra_rt::__test")
}

fn expand(attr: TokenStream, item: TokenStream, run: &str) -> TokenStream {
    let paused = match attr.to_string().trim() {
        "" => false,
        "paused" => true,
        _ => return error("expected `#[test]` or `#[test(paused)]`"),
    };
    let mut toks: Vec<TokenTree> = item.into_iter().collect();
    let Some(at) = toks
        .iter()
        .position(|t| matches!(t, TokenTree::Ident(i) if i.to_string() == "async"))
    else {
        return error("#[spectra_core::rt::test] needs an `async fn`");
    };
    toks.remove(at);
    let body = match toks.pop() {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g,
        _ => return error("expected a function body"),
    };

    let mut args: TokenStream = format!("{paused}, async move").parse().unwrap();
    args.extend([TokenTree::Group(body)]);
    let mut call: TokenStream = run.parse().unwrap();
    call.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, args))]);

    let mut out: TokenStream = "#[::core::prelude::v1::test]".parse().unwrap();
    out.extend(toks);
    out.extend([TokenTree::Group(Group::new(Delimiter::Brace, call))]);
    out
}

fn error(msg: &str) -> TokenStream {
    format!("::core::compile_error!({msg:?});").parse().unwrap()
}
