// 1. Importamos la macro desde nuestro propio crate
use enum_utils_as_str::AsStr;
use enum_utils_as_str::VariantName;

// =========================================================================
// 1. Definición de Enums de Prueba
// =========================================================================

#[derive(AsStr, VariantName, Debug, PartialEq)]
enum CommonEnum {
    #[enumeration(rename = "renamed_variant")]
    RenamedVariant,
    #[enumeration(rename = "renamed_variant", alias = "aliased_variant")]
    RenamedAliasedVariant,
    #[enumeration(alias = "aliased_variant")]
    AliasedVariant,
    Normal,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "lowercase")]
enum LowercaseEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "UPPERCASE")]
enum UppercaseEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "PascalCase")]
enum PascalCaseEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "camelCase")]
enum CamelCaseEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "snake_case")]
enum SnakeCaseEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "SCREAMING_SNAKE_CASE")]
enum ScreamingSnakeEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "kebab-case")]
enum KebabCaseEnum {
    VariantName,
}

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "SCREAMING-KEBAB-CASE")]
enum ScreamingKebabEnum {
    VariantName,
}

// =========================================================================
// 2. Tests Unitarios Estándar de Rust
// =========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_explicit_rename_and_default() {
        assert_eq!(CommonEnum::Normal.as_str(), "Normal");
        assert_eq!(CommonEnum::RenamedVariant.as_str(), "renamed_variant");
        assert_eq!(CommonEnum::AliasedVariant.as_str(), "AliasedVariant");
        assert_eq!(
            CommonEnum::RenamedAliasedVariant.as_str(),
            "renamed_variant"
        );
    }

    #[test]
    fn test_rename_all_lowercase() {
        assert_eq!(LowercaseEnum::VariantName.as_str(), "variantname");
    }

    #[test]
    fn test_rename_all_uppercase() {
        assert_eq!(UppercaseEnum::VariantName.as_str(), "VARIANTNAME");
    }

    #[test]
    fn test_rename_all_pascal_case() {
        // PascalCase debería mantener el estándar de Rust para variantes de enums
        assert_eq!(PascalCaseEnum::VariantName.as_str(), "VariantName");
    }

    #[test]
    fn test_rename_all_camel_case() {
        // La primera letra pasa a minúscula
        assert_eq!(CamelCaseEnum::VariantName.as_str(), "variantName");
    }

    #[test]
    fn test_rename_all_snake_case() {
        assert_eq!(SnakeCaseEnum::VariantName.as_str(), "variant_name");
    }

    #[test]
    fn test_rename_all_screaming_snake_case() {
        assert_eq!(ScreamingSnakeEnum::VariantName.as_str(), "VARIANT_NAME");
    }

    #[test]
    fn test_rename_all_kebab_case() {
        assert_eq!(KebabCaseEnum::VariantName.as_str(), "variant-name");
    }

    #[test]
    fn test_rename_all_screaming_kebab_case() {
        assert_eq!(ScreamingKebabEnum::VariantName.as_str(), "VARIANT-NAME");
    }

    #[test]
    fn test_rename_all_incorrect() {
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/fail/incorrect_case.rs");
    }
}
