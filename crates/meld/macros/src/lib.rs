//! Derive macros for `meld`.

#![warn(clippy::pedantic)]

use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Attribute, Data, DeriveInput, Expr, Index, Member, parse_macro_input};

/// Derives an implementation of the `Meld` trait.
///
/// See the documentation of the `meld` crate for usage.
#[proc_macro_derive(Meld, attributes(meld))]
pub fn meld(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Expands the `Meld` derive.
fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    // Extract fields
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(input, "expected a struct"));
    };
    let default = match Rule::parse(&input.attrs)? {
        Some(Rule::Skip) => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "cannot skip a whole struct",
            ));
        }
        Some(Rule::With(with)) => Some(with),
        None => None,
    };

    // Generate statements
    let mut stmts = Vec::new();
    for (idx, field) in data.fields.iter().enumerate() {
        let name = field
            .ident
            .clone()
            .map_or_else(|| Member::Unnamed(Index::from(idx)), Member::Named);
        let ty = &field.ty;
        let with = match Rule::parse(&field.attrs)? {
            Some(Rule::Skip) => continue,
            Some(Rule::With(with)) => Some(with),
            None => default.clone(),
        };
        stmts.push(if let Some(with) = with {
            // Typed to infer a closure's arguments
            quote_spanned! { with.span() =>
                let with: fn(&mut #ty, #ty) = #with;
                with(&mut self.#name, other.#name);
            }
        } else {
            quote_spanned! { ty.span() =>
                <#ty as ::meld::Meld>::meld(&mut self.#name, other.#name);
            }
        });
    }

    // Implement trait
    let name = &input.ident;
    let (generics, args, bounds) = input.generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #generics ::meld::Meld for #name #args #bounds {
            fn meld(&mut self, other: Self) {
                #({ #stmts })*
            }
        }
    })
}

/// A parsed `#[meld(...)]` attribute.
enum Rule {
    /// Leave unchanged.
    Skip,
    /// Use a strategy.
    With(Box<Expr>),
}

impl Rule {
    /// Parses the rule from a list of attributes, if any.
    fn parse(attrs: &[Attribute]) -> syn::Result<Option<Self>> {
        let mut rule = None;
        for attr in attrs.iter().filter(|attr| attr.path().is_ident("meld")) {
            attr.parse_nested_meta(|meta| {
                let next = if meta.path.is_ident("skip") {
                    Self::Skip
                } else if meta.path.is_ident("with") {
                    Self::With(Box::new(meta.value()?.parse()?))
                } else {
                    return Err(meta.error("unknown option"));
                };
                if rule.replace(next).is_some() {
                    return Err(meta.error("expected a single option"));
                }
                Ok(())
            })?;
        }
        Ok(rule)
    }
}
