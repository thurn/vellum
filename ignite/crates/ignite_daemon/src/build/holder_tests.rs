//! What a worker sees while waiting for another command in the same tree.

use super::*;

/// What a build of session `s-1` says it waits for, while a test of `session` that listed its
/// checks when the tree was at `old` has held the outputs for 49 minutes and the tree is now at
/// `files`.
fn wait_behind_a_test(name: &str, session: &str, files: &str) -> String {
    let f = fixture(name, false);
    f.git.set_tree_id(&f.dir, files);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let command = |verb: &str, session: &str, handle: &str| {
        let work = Work {
            session: Some(SessionId::new(session).unwrap()),
            ..Work::default()
        };
        let activity = steps.begin(Kind::Verb(verb.to_owned()), work);
        activity.attach_handle(&Handle::new(handle).unwrap());
        activity
    };
    let outputs = names(&["target"]);
    let test = command("test", session, "T-1");
    let reader = hold_outputs(&f.dir, &outputs, Use::Read).unwrap();
    let record = {
        let _entered = test.enter();
        holders::record(&f.dir, "rust", &outputs, false, || Some("old".to_owned()))
    };
    assert!(record.is_some());
    clock.advance(49.0 * 60.0);
    let run = command("check", "s-1", "C-2");
    let waiter = {
        let (manager, run) = (Arc::clone(&f.manager), Arc::clone(&run));
        thread::spawn(move || {
            let _entered = run.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    while run.waits().is_empty() {
        assert!(!waiter.is_finished(), "{:?}", waiter.join());
        thread::yield_now();
    }
    let said = run.waits().remove(0);
    assert!(f.launcher.builds().is_empty());
    drop((record, reader));
    let result = waiter.join().unwrap();
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    said
}

/// A worker's build waited nine minutes for its own earlier test, and was told only that
/// published products were in use.
#[test]
fn a_build_names_the_test_of_its_own_session_that_it_waits_for() {
    let said = wait_behind_a_test("own-test", "s-1", "old");
    assert_eq!(
        said,
        "your own test T-1 (rust, 49 min), which reads the outputs this build replaces"
    );
    assert_eq!(crate::steps::waited::cause(&said, false), "outputs-in-use");
}

#[test]
fn a_build_says_when_its_own_tests_results_are_for_old_files() {
    let said = wait_behind_a_test("own-old-test", "s-1", "new");
    assert_eq!(
        said,
        "your own test T-1 (rust, 49 min), which reads the outputs this build replaces; its \
         results are for the old files: `ignite stop T-1`"
    );
    assert_eq!(crate::steps::waited::cause(&said, false), "outputs-in-use");
}

#[test]
fn a_build_waiting_for_another_sessions_test_does_not_name_it() {
    let said = wait_behind_a_test("other-test", "s-2", "new");
    assert_eq!(said, "published products in use in tree-01");
}
