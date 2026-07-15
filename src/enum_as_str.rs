use proc_macro::TokenStream;
use quote::quote;
use core::str::FromStr;
use syn::{parse_macro_input, Attribute, DeriveInput};

use crate::cast_style::CaseStyle;

/// Core processing function for the `AsStr` macro.
///
/// Inspects the AST of the derived item, ensures it is an enum, parses any container-level
/// renaming styles, iterates through all variant fields (evaluating local overrides), and
/// constructs a matching block for the `as_str` helper method.
pub fn enum_as_str(input: TokenStream) -> TokenStream {
    // 1. Parse the input TokenStream into a syntax tree we can inspect
    let input = parse_macro_input!(input as DeriveInput);

    // 2. Check if the annotated item is actually an enum
    match input.data {
        syn::Data::Enum(ref data_enum) => {
            let enum_ident = &input.ident;
            let enum_len = data_enum.variants.len();
            let mut match_arms = Vec::with_capacity(enum_len);

            // Global rename configuration
            let cast_style = match recover_cast_style(&input.attrs) {
                Ok(cast_style) => cast_style,
                Err(token_stream) => return token_stream,
            };

            for variant in &data_enum.variants {
                let variant_ident = &variant.ident;
                let variant_value = recover_rename_attribute(&variant.attrs);
                let final_name = variant_value.unwrap_or_else(|| match cast_style {
                    None => variant_ident.to_string(),
                    Some(cs) => cs.apply(&variant_ident.to_string()),
                });
                match_arms.push(quote! {
                    Self::#variant_ident => #final_name,
                })
            }

            let tokens = quote! {
                impl #enum_ident {
                    /// Returns a static string slice representation of the enum variant.
                    #[inline]
                    pub const fn as_str(&self) -> &'static str {
                        match self {
                            #( #match_arms )*
                        }
                    }
                }
            };

            tokens.into()
        }
        _ => {
            // 3. If it's a struct or a union, return a compile error pointing to the item
            syn::Error::new_spanned(input, "AsStr derive macro can only be used on enums")
                .to_compile_error()
                .into()
        }
    }
}

/// Helper function that retrieves the global `rename_all` setting from the container's attributes.
///
/// Looks for attributes matching the form `#[enumeration(rename_all = "style")]`. Returns `Ok(None)`
/// if no attribute is declared, or passes a compilation error up if the string formatting style is invalid.
#[inline]
fn recover_cast_style(attributes: &[Attribute]) -> Result<Option<CaseStyle>, TokenStream> {
    for attribute in attributes {
        if attribute.path().is_ident("enumeration") {
            if let Ok(meta_list) = attribute.meta.require_list() {
                if let Ok(nested_metas) = meta_list.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                ) {
                    for meta in nested_metas {
                        if let syn::Meta::NameValue(nv) = meta {
                            if nv.path.is_ident("rename_all") {
                                if let syn::Expr::Lit(expr_lit) = nv.value {
                                    if let syn::Lit::Str(lit_str) = expr_lit.lit {
                                        let rename_all = lit_str.value();
                                        return match CaseStyle::from_str(&rename_all) {
                                            Ok(style) => Ok(Some(style)),
                                            Err(err) => Err(syn::Error::new_spanned(
                                                lit_str,
                                                err.to_string(),
                                            )
                                                .to_compile_error()
                                                .into()),
                                        };
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

/// Helper function that retrieves a single variant's `rename` override.
///
/// Looks for nested attributes of the format `#[enumeration(rename = "custom_name")]`
/// on individual enum variants.
#[inline]
fn recover_rename_attribute(attributes: &[Attribute]) -> Option<String> {
    for attribute in attributes {
        if attribute.path().is_ident("enumeration") {
            if let Ok(meta_list) = attribute.meta.require_list() {
                if let Ok(nested_metas) = meta_list.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                ) {
                    for meta in nested_metas {
                        if let syn::Meta::NameValue(nv) = meta {
                            if nv.path.is_ident("rename") {
                                if let syn::Expr::Lit(expr_lit) = nv.value {
                                    if let syn::Lit::Str(ddd) = expr_lit.lit {
                                        return Some(ddd.value());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}