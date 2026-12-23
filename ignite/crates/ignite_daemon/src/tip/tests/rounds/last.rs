//! A train runs the families that compile inside a resource after every other family.

use super::*;

/// The startup count of release train 31 compiled the app inside the benchmark guest, on every
/// core of the tip reserve. It sorts first, and `reuse = false` makes it a recheck, which a
/// round otherwise starts beside its other work.
#[test]
fn a_train_runs_a_family_that_compiles_inside_a_resource_last() {
    for reuse in [false, true] {
        let mut startup = in_family("a", "a_startup");
        startup.reuse = reuse;
        let mut recheck = in_family("c", "c_indep");
        recheck.reuse = false;
        let checks = vec![startup, in_family("b", "b_indep"), recheck];
        let resources = BTreeMap::from([("a_startup".to_owned(), vec!["bench-vm".to_owned()])]);
        let TrainResourceFixture {
            mut ctx,
            work,
            mut verifier,
            tip,
            ..
        } = train_resource_setup(checks, resources);
        ctx.config.checks.compile_inside = vec!["bench-vm".to_owned()];
        assert_eq!(
            verifier.verify(&ctx, &tip).unwrap(),
            TipOutcome::TrainChecked
        );
        let trace = work.trace.lock().unwrap().clone();
        let pos = |label: &str| trace.iter().position(|e| e == label).unwrap();
        let startup = pos("enter:a_startup:a");
        assert!(pos("done:b_indep:b") < startup, "{trace:?}");
        assert!(pos("done:c_indep:c") < startup, "{trace:?}");
        assert_eq!(work.inner.runs().iter().flat_map(|r| &r.2).count(), 3);
    }
}
