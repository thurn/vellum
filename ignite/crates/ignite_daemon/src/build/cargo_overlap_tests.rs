//! A request that waits behind a build of some of the same packages builds only the rest.

use super::*;

/// Starts a build of `a`, asks for each of `waiting` while it runs, edits `edited`, and lets
/// every build end. Returns the package arguments of each build and how many callers built.
fn replay(
    name: &str,
    product: &'static str,
    waiting: &[&[&str]],
    edited: Option<&str>,
) -> (Vec<Vec<String>>, usize) {
    let f = with_two_packages(fixture(name, true));
    let ask = |packages: &[&str]| {
        let (manager, packages) = (Arc::clone(&f.manager), names(packages));
        thread::spawn(move || manager.ensure(&tree(), product, &packages))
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
            replay(name, "tests", waiting, None),
            (vec![a.clone(), b.clone()], 2),
            "{name}"
        );
    }
}

/// `b` depends on `a`, so an edit to `a` during the wait leaves nothing to reuse.
#[test]
fn a_dependency_edited_during_the_wait_is_built_again() {
    assert_eq!(
        replay("overlap-edited", "tests", &[&["a", "b"]], Some("a")),
        (vec![names(&["-p", "a"]), names(&["-p", "a", "-p", "b"])], 2)
    );
}

/// The focused test target selector survives narrowing and also applies when a dependency edit
/// requires the original selection to build again.
#[test]
fn overlapping_focused_requests_build_only_test_targets() {
    let a = names(&["-p", "a", "--tests"]);
    assert_eq!(
        replay("focused-overlap", "test-targets", &[&["a", "b"]], None),
        (vec![a.clone(), names(&["-p", "b", "--tests"])], 2)
    );
    assert_eq!(
        replay(
            "focused-overlap-edited",
            "test-targets",
            &[&["a", "b"]],
            Some("a")
        ),
        (vec![a, names(&["-p", "a", "-p", "b", "--tests"])], 2)
    );
}

/// A request for `a` waited for the build of `a` and `b`, and then also for the build of another
/// product that took the outputs next.
#[test]
fn a_covered_package_request_does_not_wait_for_the_next_products_build() {
    let f = with_two_packages(fixture("overlap-covered", true));
    let ask = |packages: &[&str]| {
        let (manager, packages) = (Arc::clone(&f.manager), names(packages));
        thread::spawn(move || manager.ensure(&tree(), "tests", &packages))
    };
    let both = ask(&["a", "b"]);
    f.launcher.wait_for(|s| s.active == 1);
    let covered = ask(&["a"]);
    until_waiting(&f.manager, (0, 1));
    let plan = f.manager.plan(&tree(), "lint", &[]).unwrap();
    let flight = Arc::new(Flight::new(plan.product.outputs.clone(), None, None));
    let key = (plan.request.clone(), plan.hash.clone());
    let mut state = lock(&f.manager.state);
    state.flights.insert(key, Arc::clone(&flight));
    drop(state);
    let _next = crate::build::flight::FlightGuard::new(&f.manager, plan.request, plan.hash, flight);
    f.launcher.release_one();
    assert!(matches!(both.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(covered.join().unwrap(), BuildResult::Current);
    assert_eq!(f.launcher.builds().len(), 1);
}
