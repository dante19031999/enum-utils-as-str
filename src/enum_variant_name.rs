use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

/// Core processing function for the `VariantName` macro.
///
/// Inspects the AST of the derived item, ensures it is an enum, and maps each variant
/// to its raw, unmodified identifier as a static string slice.
pub fn enum_variant_name(input: TokenStream) -> TokenStream {
    // 1. Parse the input TokenStream into a syntax tree we can inspect
    let input = parse_macro_input!(input as DeriveInput);

    // 2. Check if the annotated item is actually an enum
    match input.data {
        syn::Data::Enum(ref data_enum) => {
            let enum_ident = &input.ident;
            let enum_len = data_enum.variants.len();
            let mut match_arms = Vec::with_capacity(enum_len);

            for variant in &data_enum.variants {
                let variant_ident = &variant.ident;
                let final_name = variant_ident.to_string();

                match_arms.push(quote! {
                    Self::#variant_ident => #final_name,
                });
            }

            let tokens = quote! {
                impl #enum_ident {
                    /// Returns the exact, unmodified name of the enum variant as written in the source code.
                    #[inline]
                    pub fn variant_name(&self) -> &'static str {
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
            syn::Error::new_spanned(input, "VariantName derive macro can only be used on enums")
                .to_compile_error()
                .into()
        }
    }
}