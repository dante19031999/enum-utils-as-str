use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

/// Core processing function for the `AsRefStr` macro.
///
/// Calls the standard `enum_as_str` generator code to output the underlying structural `.as_str()`
/// match logic, then appends the implementation block for the standard library's [`AsRef<str>`] trait.
pub fn enum_as_ref_str(input: TokenStream) -> TokenStream {
    let input_for_as_str = input.clone();

    // 1. Generate the base inherent `as_str` implementation
    let mut as_str_tokens: TokenStream =
        crate::enum_as_str::enum_as_str(input_for_as_str);

    // 2. Parse the input to extract the identifier of the enum
    let input_parsed = parse_macro_input!(input as DeriveInput);
    let enum_ident = &input_parsed.ident;

    // 3. Generate the AsRef implementation block and convert it to a native TokenStream
    let as_ref_tokens: TokenStream = quote! {
        impl ::core::convert::AsRef<str> for #enum_ident {
            #[inline]
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }
    }.into();

    // 4. Combine both streams together
    as_str_tokens.extend(as_ref_tokens);

    as_str_tokens
}