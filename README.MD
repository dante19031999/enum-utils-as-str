[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/dante19031999/enum-utils-as-str/tree/main?tab=Apache-2.0-1-ov-file#readme)
[![No Std](https://img.shields.io/badge/no__std-compatible-success.svg)](#)
[![Rust Version](https://img.shields.io/badge/rustc-1.56+-lightgray.svg?logo=rust)](https://blog.rust-lang.org/2021/10/21/Rust-1.56.0.html)
[![Cargo Version](https://img.shields.io/crates/v/enum-utils-as-str.svg)](https://crates.io/crates/enum-utils-as-str)
[![Documentation](https://docs.rs/enum-utils-as-str/badge.svg)](https://docs.rs/enum-utils-as-str)

# enum-utils-as-str

`enum_utils_as_str` provides robust, zero-allocation procedural derive macros to easily convert Rust enum variants into static string slices (`&'static str`).

It serves as the string-serialization companion crate for `enum_utils` and is built to be fully compatible with its naming and variant conversion styles—which directly mirror `serde`'s structural translations and `rename_all` rules.

## Features

* **Zero Allocation:** Converts enums to static string slices (`&'static str`) at lightning speed using clean, generated match arms.
* **Serde Compatibility:** Out-of-the-box support for `rename_all` case conversion styles.
* **Variant Overrides:** Granular, variant-level string overrides using `rename` and `alias` attributes.
* **Metadata Extraction:** Extract the raw source-code identifier of a variant (ignoring serialization rules) using the `VariantName` macro.

---

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
enum_utils_as_str = "0.1.0"

```

---

## Quick Start

### 1. `AsStr` and `AsRefStr` (With Casing & Renaming)

Use `AsStr` to generate an inherent `.as_str()` method. Use `AsRefStr` to generate both `.as_str()` *and* the standard library's `AsRef<str>` trait implementation.

```rust
use enum_utils_as_str::AsRefStr;

#[derive(AsRefStr, Debug, PartialEq)]
#[enumeration(rename_all = "snake_case")]
enum LogLevel {
    Info,
    WarnMsg,
    #[enumeration(rename = "CRITICAL_ERROR")]
    Fatal,
}

fn main() {
    // Inherent .as_str() method
    assert_eq!(LogLevel::Info.as_str(), "info");
    assert_eq!(LogLevel::WarnMsg.as_str(), "warn_msg");
    assert_eq!(LogLevel::Fatal.as_str(), "CRITICAL_ERROR");

    // AsRef<str> trait implementation (provided by AsRefStr)
    check_level(&LogLevel::WarnMsg, "warn_msg");
}

fn check_level<T: AsRef<str>>(level: &T, expected: &str) {
    assert_eq!(level.as_ref(), expected);
}

```

### 2. `VariantName` (Raw Identifiers)

If you need the exact identifier of the variant as written in your Rust source code (completely ignoring any serialization, `rename_all`, or `rename` attributes), use `VariantName`.

```rust
use enum_utils_as_str::{AsStr, VariantName};

#[derive(AsStr, VariantName)]
#[enumeration(rename_all = "kebab-case")]
enum UserRole {
    #[enumeration(rename = "root-user")]
    SuperAdmin,
    RegularUser,
}

fn main() {
    let role = UserRole::SuperAdmin;

    // .as_str() respects the custom rename and casing styling
    assert_eq!(role.as_str(), "root-user");

    // .variant_name() returns the raw code identifier exactly as-is
    assert_eq!(role.variant_name(), "SuperAdmin");
}

```

---

## Attribute Reference

You can customize the string output using the `#[enumeration(...)]` helper attribute:

| Attribute | Applied To | Description | Example |
| --- | --- | --- | --- |
| **`rename_all = "..."`** | Container (Enum) | Translates all variants into a specific casing style. | `#[enumeration(rename_all = "camelCase")]` |
| **`rename = "..."`** | Variant | Overrides the serialized name of a specific variant. | `#[enumeration(rename = "custom_name")]` |
| **`alias = "..."`** | Variant | Allows compatibility/aliasing (useful for parsers and companion crates). | `#[enumeration(alias = "alternate_name")]` |

### Supported Case Styles for `rename_all`

* `lowercase`
* `UPPERCASE`
* `PascalCase`
* `camelCase`
* `snake_case`
* `SCREAMING_SNAKE_CASE`
* `kebab-case`
* `SCREAMING-KEBAB-CASE`

---

## License & Attribution

This project is licensed under the **Apache License, Version 2.0**.

> **Attribution Note:**
> Portions of the underlying casing translation algorithms and attribute parsing strategies are adapted from `serde_derive` (Copyright © 2017 The Serde Developers). The original code is dual-licensed under the MIT and Apache-2.0 licenses.