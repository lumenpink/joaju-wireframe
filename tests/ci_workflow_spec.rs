//! Test ensuring CI workflow runs in the official gost-ci-cross container.

#[test]
fn test_ci_workflow_uses_gost_cross_container() {
    let ci_yaml =
        std::fs::read_to_string(".forgejo/workflows/ci.yaml").expect("ci.yaml must exist");
    assert!(ci_yaml.contains("gambi.2lp.in/lumen/gost-ci-cross:latest"));
    assert!(ci_yaml.contains("ubuntu-latest"));
    assert!(
        ci_yaml.contains("Bearer"),
        "CI workflow must configure cargo token with Bearer prefix"
    );
}
