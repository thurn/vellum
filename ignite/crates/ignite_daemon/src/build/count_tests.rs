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

#[test]
fn one_torn_record_rejects_the_count_even_if_another_unit_is_intact() {
    let f = fixture("torn-units", false);
    f.launcher.with(|s|s.units=vec![
        r#"{"crate_name":"app","mode":"cachegrind","instructions":21,"cpu_s":1,"rebuilt":true}"#.into(),
        r#"{"crate_name":"app","mode":"#.into(),
    ]);
    let counted = f
        .manager
        .counted(&tree(), "tests", &names(&["app"]))
        .unwrap();
    assert!(matches!(counted, BuildResult::Failed { .. }));
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &[]),
        BuildResult::Built { .. }
    ));
}
