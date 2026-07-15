use enum_utils_as_str::AsStr;
use enum_utils_as_str::VariantName;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_variant_name() {
        assert_eq!(CommonEnum::AliasedVariant.variant_name(), "AliasedVariant");
        assert_eq!(CommonEnum::RenamedVariant.variant_name(), "RenamedVariant");
        assert_eq!(
            CommonEnum::RenamedAliasedVariant.variant_name(),
            "RenamedAliasedVariant"
        );
        assert_eq!(CommonEnum::AliasedVariant.variant_name(), "AliasedVariant");
        assert_eq!(CommonEnum::Normal.variant_name(), "Normal");
    }
}
