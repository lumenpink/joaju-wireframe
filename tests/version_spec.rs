#[test]
fn test_rust_version_constant() {
    assert!(
        !joaju_wireframe::VERSION.is_empty(),
        "VERSION const cannot be empty"
    );
    assert!(
        joaju_wireframe::VERSION.starts_with("0.") || joaju_wireframe::VERSION.starts_with("1."),
        "VERSION should start with SemVer major digit"
    );
}

#[test]
fn test_ci_workflow_kombinat_notification() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml.contains("http://127.0.0.1:4040/api/cascade/dispatch"),
        "CI workflow must notify Kombinat cascade daemon on release"
    );
    assert!(
        ci_yaml.contains("http://172.17.0.1:4040/api/cascade/dispatch"),
        "CI workflow must include docker bridge fallback for Kombinat"
    );
}

#[test]
fn test_ci_workflow_no_jq_and_deduplicated_registry() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        !ci_yaml.contains("jq "),
        "CI workflow must not depend on jq"
    );
    assert!(
        ci_yaml.contains("python3 -c"),
        "CI workflow must extract version using native python"
    );
    assert!(
        !ci_yaml.contains("[registries.lumen]"),
        "CI workflow must not declare duplicate lumen registry"
    );
    assert!(
        ci_yaml.contains("cargo publish --registry gambi"),
        "CI workflow must publish to registry gambi"
    );
    assert!(
        !ci_yaml.contains("Sovereign"),
        "CI workflow must not contain imperialist words"
    );
}
