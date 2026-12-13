use super::*;

#[test]
fn a_failed_counter_does_not_replace_a_product_pass_or_poison_a_later_attempt() {
    let f = fixture("counted", false);
    let builds = &f.manager;
    assert!(matches!(
        builds.ensure(&tree(), "tests", &[]),
        BuildResult::Built { .. }
    ));
    f.launcher.with(|s| s.failing = Some((Some(1), false)));
    let counted = || builds.counted(&tree(), "tests", &names(&["app"])).unwrap();
    assert!(matches!(counted(), BuildResult::Failed { .. }));
    assert_eq!(builds.ensure(&tree(), "tests", &[]), BuildResult::Current);
    f.launcher.with(|s| s.failing = None);
    assert!(matches!(counted(), BuildResult::Built { .. }));
    assert_eq!(builds.ensure(&tree(), "tests", &[]), BuildResult::Current);
    let scopes = f.launcher.with(|state| {
        state
            .runs
            .iter()
            .map(|spec| {
                spec.env
                    .iter()
                    .find(|(key, _)| key == crate::wrap::COUNT_ENV)
                    .map(|(_, value)| value.clone())
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(scopes, vec![None, Some("app".into()), Some("app".into())]);
}
