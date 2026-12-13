use super::*;

#[test]
fn native_sweeps_keep_missing_platforms_visible_and_the_rollback_restores_candidates() {
    use ignite_core::{manifest::Manifest, tipround::native::schedules};
    let mut config = World::new().ctx("m-1").config;
    let manifest = Manifest::from_files(&[(
        "checks/test.toml".into(),
        r#"
[family.smoke]
kind="regression"
adapter="jsonl"
platforms=["windows","macos"]
native_tier="scheduled"
list="list"
run="run {checks}"
inputs=["src"]
"#
        .into(),
    )])
    .unwrap();
    config.candidate.enabled = true;
    assert!(schedules(&config, &manifest).is_empty());
    config.gate.zero_extra_builds = true;
    let jobs = schedules(&config, &manifest);
    assert_eq!(jobs.len(), 2);
    assert!(jobs.iter().any(|s| s.host.as_deref() == Some("windows")));
    assert!(
        jobs.iter()
            .any(|s| s.platform == Os::Macos && s.host.is_none())
    );
    config.candidate.enabled = false;
    assert!(schedules(&config, &manifest).is_empty());
}
