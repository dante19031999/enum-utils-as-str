// 1. Importamos la macro desde nuestro propio crate
use enum_utils_as_str::AsRefStr;
use enum_utils_as_str::VariantName;

// =========================================================================
// 1. Definición de Enums de Prueba
// =========================================================================

#[derive(AsRefStr, VariantName, Debug, PartialEq)]
enum CommonEnum {
    #[enumeration(rename = "renamed_variant")]
    RenamedVariant,
    #[enumeration(rename = "renamed_variant", alias = "aliased_variant")]
    RenamedAliasedVariant,
    #[enumeration(alias = "aliased_variant")]
    AliasedVariant,
    Normal,
}

// =========================================================================
// 2. Tests Unitarios Estándar de Rust
// =========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_explicit_rename_and_default() {
        assert!("Normal".eq(CommonEnum::Normal.as_ref()));
        assert!("renamed_variant".eq(CommonEnum::RenamedVariant.as_ref()));
        assert!("AliasedVariant".eq(CommonEnum::AliasedVariant.as_ref()));
        assert!("renamed_variant".eq(CommonEnum::RenamedAliasedVariant.as_ref()));
    }
}
