//! A request that waits behind a build of some of the same packages builds only the rest.

use super::*;

/// Starts a build of `a`, asks for each of `waiting` while it runs, edits `edited`, and lets
/// every build end. Returns the package arguments of each build and how many callers built.
fn replay(name: &str, waiting: &[&[&str]], edited: Option<&str>) -> (Vec<Vec<String>>, usize) {
    let f = with_two_packages(fixture(name, true));
    let ask = |packages: &[&str]| {
        let (manager, packages) = (Arc::clone(&f.manager), names(packages));
        thread::spawn(move || manager.ensure(&tree(), "tests", &packages))
    };
    let mut callers = vec![ask(&["a"])];
    f.launcher.wait_for(|s| s.active == 1);
    callers.extend(waiting.iter().map(|packages| ask(packages)));
    until_waiting(&f.manager, (0, waiting.len()));
    if let Some(package) = edited {
        f.git.set_object(package, oid('2'));
    }
    f.launcher.with(|s| s.released = usize::MAX);
    let built = callers
        .into_iter()
        .map(|caller| caller.join().unwrap())
        .filter(|result| matches!(result, BuildResult::Built { .. }))
        .count();
    let builds = f.launcher.builds();
    let selections = builds.iter().map(|args| args[3..].to_vec()).collect();
    (selections, built)
}

/// The request for `a` and `b` compiled `a`'s tests a second time after waiting for them.
/// A second waiter must not bring `a` back through a combined command either.
#[test]
fn a_mixed_request_that_waited_builds_only_the_packages_still_missing() {
    let a = names(&["-p", "a"]);
    let b = names(&["-p", "b"]);
    for (name, waiting) in [
        ("overlap", &[&["a", "b"][..]][..]),
        ("overlap-union", &[&["a", "b"], &["b"]]),
    ] {
        assert_eq!(
            replay(name, waiting, None),
            (vec![a.clone(), b.clone()], 2),
            "{name}"
        );
    }
}

/// `b` depends on `a`, so an edit to `a` during the wait leaves nothing to reuse.
#[test]
fn a_dependency_edited_during_the_wait_is_built_again() {
    assert_eq!(
        replay("overlap-edited", &[&["a", "b"]], Some("a")),
        (vec![names(&["-p", "a"]), names(&["-p", "a", "-p", "b"])], 2)
    );
}
