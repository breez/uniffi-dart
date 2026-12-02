use anyhow::Result;

#[test]
fn builtin_identifiers() -> Result<()> {
    uniffi_dart::testing::run_test("builtin_identifiers", "src/api.udl", None)
}
