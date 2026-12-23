//! Which module of a flat crate names which other: a line of JSON for each source folder given. Read from Rust's syntax tree,
//! so that words in comments and strings are no ties. A tie is a path that begins with `crate::MODULE`; in a crate whose
//! modules all lie side by side there is no other way to name one. What stands under `#[cfg(test)]` is left out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit_mut::VisitMut;

/// Takes out every item that is compiled for tests only.
struct WithoutTests;

impl VisitMut for WithoutTests {
    fn visit_file_mut(&mut self, file: &mut syn::File) {
        file.items.retain(|item| !for_tests(item));
        syn::visit_mut::visit_file_mut(self, file);
    }
    fn visit_item_mod_mut(&mut self, module: &mut syn::ItemMod) {
        if let Some((_, items)) = &mut module.content {
            items.retain(|item| !for_tests(item));
        }
        syn::visit_mut::visit_item_mod_mut(self, module);
    }
}

fn for_tests(item: &syn::Item) -> bool {
    let attributes = match item {
        syn::Item::Mod(item) => &item.attrs,
        syn::Item::Fn(item) => &item.attrs,
        syn::Item::Use(item) => &item.attrs,
        syn::Item::Impl(item) => &item.attrs,
        syn::Item::Struct(item) => &item.attrs,
        syn::Item::Const(item) => &item.attrs,
        _ => return false,
    };
    attributes.iter().any(|a| a.path().is_ident("cfg") && a.meta.to_token_stream().to_string().replace(' ', "") == "cfg(test)")
}

/// Every name that follows `crate::`, also inside braces and in what a macro is given.
fn named_after_crate(tokens: TokenStream, found: &mut BTreeSet<String>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(group) = token {
            named_after_crate(group.stream(), found);
        }
        let colon = |at: usize| matches!(tokens.get(at), Some(TokenTree::Punct(p)) if p.as_char() == ':');
        let is_crate = matches!(token, TokenTree::Ident(name) if name == "crate");
        if is_crate && colon(i + 1) && colon(i + 2) {
            match tokens.get(i + 3) {
                Some(TokenTree::Ident(name)) => {
                    found.insert(name.to_string());
                }
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => first_names(group.stream(), found),
                _ => {}
            }
        }
    }
}

/// The first name of each part of `{a::b, c::{d, e}}`.
fn first_names(tokens: TokenStream, found: &mut BTreeSet<String>) {
    let mut begins = true;
    for token in tokens {
        match token {
            TokenTree::Ident(name) if begins => {
                found.insert(name.to_string());
                begins = false;
            }
            TokenTree::Punct(p) if p.as_char() == ',' => begins = true,
            _ => {}
        }
    }
}

fn main() {
    for folder in std::env::args().skip(1) {
        let mut named = BTreeMap::new();
        for entry in std::fs::read_dir(&folder).expect("a folder of sources") {
            let path = entry.expect("an entry").path();
            let module = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default().to_owned();
            if path.extension().is_none_or(|kind| kind != "rs") || ["lib", "main", "cli"].contains(&module.as_str()) {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a source");
            let mut file = syn::parse_file(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            WithoutTests.visit_file_mut(&mut file);
            let mut found = BTreeSet::new();
            named_after_crate(file.into_token_stream(), &mut found);
            named.insert(module, found);
        }
        let mut ties = Vec::new();
        for (from, names) in &named {
            ties.extend(names.iter().filter(|to| *to != from && named.contains_key(*to)).map(|to| [from, to]));
        }
        let name = Path::new(&folder).file_name().and_then(|name| name.to_str()).unwrap_or_default();
        println!("{}", serde_json::json!({ "at": name, "modules": named.keys().collect::<Vec<_>>(), "ties": ties }));
    }
}
