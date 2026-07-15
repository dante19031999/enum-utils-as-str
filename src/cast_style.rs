use core::fmt::{Debug, Display};
use core::str::FromStr;

/// Error type indicating that a string could not be parsed into a valid [`CaseStyle`].
#[derive(Clone, Debug)]
pub struct InvalidCastStyle {
    /// The invalid case style string that caused the error.
    pub case_style: String,
}

impl Display for InvalidCastStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid cast style: {}", self.case_style)
    }
}

impl std::error::Error for InvalidCastStyle {}

/// Represents the different naming conventions (case styles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaseStyle {
    /// Lowercase style (e.g., `lowercase`).
    Lowercase,
    /// Uppercase style (e.g., `UPPERCASE`).
    Uppercase,
    /// PascalCase style (e.g., `PascalCase`).
    PascalCase,
    /// camelCase style (e.g., `camelCase`).
    CamelCase,
    /// snake_case style (e.g., `snake_case`).
    SnakeCase,
    /// SCREAMING_SNAKE_CASE style (e.g., `SCREAMING_SNAKE_CASE`).
    ScreamingSnakeCase,
    /// kebab-case style (e.g., `kebab-case`).
    KebabCase,
    /// SCREAMING-KEBAB-CASE style (e.g., `SCREAMING-KEBAB-CASE`).
    ScreamingKebabCase,
}

impl CaseStyle {
    /// Returns the standard string representation of the casing convention.
    pub const fn get_value(&self) -> &'static str {
        match self {
            CaseStyle::Lowercase => "lowercase",
            CaseStyle::Uppercase => "UPPERCASE",
            CaseStyle::PascalCase => "PascalCase",
            CaseStyle::CamelCase => "camelCase",
            CaseStyle::SnakeCase => "snake_case",
            CaseStyle::ScreamingSnakeCase => "SCREAMING_SNAKE_CASE",
            CaseStyle::KebabCase => "kebab-case",
            CaseStyle::ScreamingKebabCase => "SCREAMING-KEBAB-CASE",
        }
    }

    /// Attempts to match a string slice to a known [`CaseStyle`].
    ///
    /// This includes aliases for variant formatting conventions (e.g., both
    /// `"snake_case"` and `"SCREAMING_SNAKE_CASE"` resolve to standard types).
    pub fn from_value(value: &str) -> Option<CaseStyle> {
        match value {
            "lowercase" => Some(CaseStyle::Lowercase),
            "UPPERCASE" => Some(CaseStyle::Uppercase),
            "PascalCase" => Some(CaseStyle::PascalCase),
            "camelCase" => Some(CaseStyle::CamelCase),
            "snake_case" => Some(CaseStyle::SnakeCase),
            "kebab-case" => Some(CaseStyle::KebabCase),
            "SCREAMING_SNAKE_CASE" => Some(CaseStyle::ScreamingSnakeCase),
            "SCREAMING-KEBAB-CASE" => Some(CaseStyle::ScreamingKebabCase),
            _ => None,
        }
    }
}

impl FromStr for CaseStyle {
    type Err = InvalidCastStyle;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_value(s).ok_or_else(|| InvalidCastStyle {
            case_style: s.to_string(),
        })
    }
}

impl Display for CaseStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_value())
    }
}

impl CaseStyle {
    /// Applies the chosen naming convention to a given string slice.
    ///
    /// # Implementation Note
    /// Adapted from `serde_derive` (Copyright (c) 2017 The Serde Developers).
    /// Licensed under MIT / Apache 2.0.
    /// Source: <https://github.com/serde-rs/serde/blob/master/serde_derive/src/internals/case.rs>
    pub fn apply(&self, variant: &str) -> String {
        Self::apply_to_variant(*self, variant)
    }

    /// Internal helper to transform the variant naming convention.
    fn apply_to_variant(style: CaseStyle, variant: &str) -> String {
        match style {
            CaseStyle::Lowercase => variant.to_ascii_lowercase(),
            CaseStyle::Uppercase => variant.to_ascii_uppercase(),
            CaseStyle::PascalCase => variant.to_owned(), // PascalCase is the default idiomatic Rust style for enum variants
            CaseStyle::CamelCase => {
                if variant.is_empty() {
                    String::new()
                } else {
                    variant[..1].to_ascii_lowercase() + &variant[1..]
                }
            }
            CaseStyle::SnakeCase => {
                let mut snake = String::new();
                for (i, ch) in variant.char_indices() {
                    if i > 0 && ch.is_uppercase() {
                        snake.push('_');
                    }
                    snake.push(ch.to_ascii_lowercase());
                }
                snake
            }
            CaseStyle::ScreamingSnakeCase => {
                Self::apply_to_variant(CaseStyle::SnakeCase, variant).to_ascii_uppercase()
            }
            CaseStyle::KebabCase => {
                Self::apply_to_variant(CaseStyle::SnakeCase, variant).replace('_', "-")
            }
            CaseStyle::ScreamingKebabCase => {
                Self::apply_to_variant(CaseStyle::ScreamingSnakeCase, variant).replace('_', "-")
            }
        }
    }
}
