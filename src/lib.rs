//! # enum_utils_as_str
//!
//! This crate provides robust, zero-allocation derive macros for converting Rust enum variants
//! into static string slices (`&'static str`).
//!
//! ## Relationship to `enum_utils` and `serde`
//! `enum_utils_as_str` is the string-serialization companion for the `enum_utils` crate.
//! It was designed to be fully compatible with `enum_utils`'s naming and variant conversion
//! styling, which itself mirrors `serde`'s structural translations and `rename_all` behavioral rules.
//!
//! ## License & Attribution
//! Portions of the casing translation and attribute parsing logic are adapted from `serde_derive`
//! (Copyright (c) 2017 The Serde Developers), which is dual-licensed under the MIT and Apache-2.0 licenses.
//! The rest of this crate is licensed under the Apache License, Version 2.0.

extern crate proc_macro;

use proc_macro::TokenStream;

mod cast_style;
mod enum_as_str;
mod enum_as_ref_str;
mod enum_variant_name;

/// Derives the inherent `as_str(&self) -> &'static str` method for an enum.
///
/// This macro parses all the variants of an enum and generates a fast, zero-allocation match expression
/// mapping each variant to its corresponding string representation.
///
/// # Helper Attributes
///
/// You can customize the resulting strings using the helper attribute `#[enumeration(...)]`:
///
/// - **`#[enumeration(rename_all = "case_style")]`**: Applied to the enum declaration itself.
///   It converts the names of all variants to the specified case style. Compatible values are:
///   - `"lowercase"`
///   - `"UPPERCASE"`
///   - `"PascalCase"`
///   - `"camelCase"`
///   - `"snake_case"`
///   - `"SCREAMING_SNAKE_CASE"`
///   - `"kebab-case"`
///   - `"SCREAMING-KEBAB-CASE"`
///
/// - **`#[enumeration(rename = "custom_string")]`**: Applied directly to a variant.
///   Overrides any global casing conversion or default variant name with the custom string provided.
///
/// # Examples
///
/// ```rust
/// use enum_utils_as_str::AsStr;
///
/// #[derive(AsStr)]
/// #[enumeration(rename_all = "snake_case")]
/// enum LogLevel {
///     Info,
///     WarnMsg,
///     #[enumeration(rename = "CRITICAL_ERROR")]
///     Fatal,
/// }
///
/// assert_eq!(LogLevel::Info.as_str(), "info");
/// assert_eq!(LogLevel::WarnMsg.as_str(), "warn_msg");
/// assert_eq!(LogLevel::Fatal.as_str(), "CRITICAL_ERROR");
/// ```
#[proc_macro_derive(AsStr, attributes(rename_all, enumeration))]
pub fn enum_as_str_derive(input: TokenStream) -> TokenStream {
    enum_as_str::enum_as_str(input)
}

/// Derives both the inherent `as_str(&self) -> &'static str` method and the [`AsRef<str>`] trait.
///
/// This is a convenience macro that internally runs the [`AsStr`] generator and automatically
/// generates a corresponding implementation for `AsRef<str>` by delegating directly to `.as_str()`.
///
/// # Helper Attributes
/// Supports the exact same container and variant attributes as the [`AsStr`] macro:
/// - `#[enumeration(rename_all = "...")]`
/// - `#[enumeration(rename = "...")]`
///
/// # Examples
///
/// ```rust
/// use enum_utils_as_str::AsRefStr;
///
/// #[derive(AsRefStr)]
/// #[enumeration(rename_all = "kebab-case")]
/// enum UserRole {
///     SuperAdmin,
///     RegularUser,
/// }
///
/// let role = UserRole::SuperAdmin;
///
/// // Works via AsRef<str>
/// assert_eq!(role.as_ref(), "super-admin");
/// // Also exposes the inherent as_str method
/// assert_eq!(role.as_str(), "super-admin");
/// ```
#[proc_macro_derive(AsRefStr, attributes(rename_all, enumeration))]
pub fn enum_as_ref_str_derive(input: TokenStream) -> TokenStream {
    enum_as_ref_str::enum_as_ref_str(input)
}

/// Derives the inherent `variant_name(&self) -> &'static str` method for an enum.
///
/// Unlike [`AsStr`], which respects global `rename_all` styling and variant-level `rename`
/// or `alias` attributes, `VariantName` always returns the raw, unmodified identifier of the variant
/// exactly as it was written in the Rust source code.
///
/// # Examples
///
/// ```rust
/// use enum_utils_as_str::VariantName;
///
/// #[derive(VariantName)]
/// enum CommonEnum {
///     #[enumeration(rename = "renamed_variant")]
///     RenamedVariant,
///     #[enumeration(rename = "renamed_variant", alias = "aliased_variant")]
///     RenamedAliasedVariant,
///     #[enumeration(alias = "aliased_variant")]
///     AliasedVariant,
///     Normal,
/// }
///
/// assert_eq!(CommonEnum::AliasedVariant.variant_name(), "AliasedVariant");
/// assert_eq!(CommonEnum::RenamedVariant.variant_name(), "RenamedVariant");
/// assert_eq!(CommonEnum::RenamedAliasedVariant.variant_name(), "RenamedAliasedVariant");
/// assert_eq!(CommonEnum::Normal.variant_name(), "Normal");
/// ```
#[proc_macro_derive(VariantName, attributes(enumeration))]
pub fn enum_variant_name_derive(input: TokenStream) -> TokenStream {
    enum_variant_name::enum_variant_name(input)
}