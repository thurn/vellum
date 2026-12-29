//! The daemon receives only selections the verb is still about to build.
use super::*;

#[test]
fn a_verb_pairs_only_live_requests_for_the_same_product_and_tree() {
    let host = Arc::new(FakeHost::default());
    let builds = RemoteBuilds::new(remote(host.clone()), Arc::new(|_, _| true));
    let tree = TreeId::new("tree-01").unwrap();
    let owner = BuildFor {
        class: Class::Agent,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: None,
        sweep_cores: None,
        family: Some("portable".into()),
    };
    let peer = BuildFor {
        family: Some("platform".into()),
        ..owner.clone()
    };
    let packages = vec!["core".into(), "rules".into()];
    let requests = [
        ("tests".into(), packages.clone(), owner.clone()),
        ("other".into(), vec!["unrelated".into()], peer.clone()),
        ("tests".into(), vec!["cards".into(), "rules".into()], peer),
    ];
    let pending = builds.stage_pending(&tree, &requests);
    builds.ensure_for(&tree, "tests", &packages, &owner);
    builds.ensure_for(&TreeId::new("tree-02").unwrap(), "tests", &packages, &owner);
    let targets = [("fast".to_owned(), "core/tests/fast.rs".to_owned())].into();
    builds.ensure_tests(&tree, "tests", &packages[..1], &targets, &owner);
    drop(pending);
    builds.ensure_for(&tree, "tests", &packages, &owner);
    let calls = host.builds();
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[0].0.packages, packages);
    assert_eq!(calls[0].0.next_packages, ["cards", "rules"]);
    assert!(calls[1].0.next_packages.is_empty());
    assert!(calls[2].0.next_packages.is_empty());
    assert_eq!(calls[2].0.test_targets, targets);
    assert!(calls[3].0.next_packages.is_empty());
    assert!(calls[3].0.test_targets.is_empty());
}

#[test]
fn a_verb_pairs_only_live_programs_in_the_same_tree() {
    let host = Arc::new(FakeHost::default());
    let builds = RemoteBuilds::new(remote(host.clone()), Arc::new(|_, _| true));
    let tree = TreeId::new("tree-01").unwrap();
    let owner = BuildFor {
        class: Class::Land,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: None,
        sweep_cores: None,
        family: Some("play".into()),
    };
    let requests = [
        ("player".into(), vec![], owner.clone()),
        (
            "dump".into(),
            vec![],
            BuildFor {
                family: Some("text".into()),
                ..owner.clone()
            },
        ),
    ];
    let pending = builds.stage_pending(&tree, &requests);
    builds.ensure_for(&tree, "player", &[], &owner);
    builds.ensure_for(&TreeId::new("tree-02").unwrap(), "player", &[], &owner);
    drop(pending);
    builds.ensure_for(&tree, "player", &[], &owner);
    let calls = host.builds();
    assert_eq!(calls[0].0.next_program.as_deref(), Some("dump"));
    assert!(calls[0].0.next_packages.is_empty());
    assert!(calls[1].0.next_program.is_none());
    assert!(calls[2].0.next_program.is_none());
}
