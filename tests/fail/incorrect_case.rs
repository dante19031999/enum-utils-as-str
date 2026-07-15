// tests/fail/incorrect_case.rs
use enum_utils_as_str::AsStr;

#[derive(AsStr, Debug, PartialEq)]
#[enumeration(rename_all = "incorrect case")]
enum IncorrectCaseEnum {
    VariantName,
}

fn main() {}