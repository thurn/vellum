//! What a cleanup says it waits for.

use ignite_core::ids::{Handle, SessionId};

use super::*;
use crate::steps::{Activity, Kind, Steps, Work};

/// The record of a cleanup's wait named only the lock, or a process such as `cargo`. It names
/// the check that keeps the tree in use, and says for how long.
#[test]
fn a_cleanup_names_the_check_it_waits_for_and_the_time() {
    let f = Fixture::new(1, 1);
    let lease = f.lease("T.1", false);
    // Over the 15-byte hard ceiling, so the build cannot start before the cleanup.
    write(&lease.path, "out/compiled", "nineteen bytes here");
    let steps = Steps::new(f.clock.clone());
    let begin = |verb: &str, handle: &str| -> Arc<Activity> {
        let work = Work {
            session: Some(SessionId::new("s-1").unwrap()),
            ..Work::default()
        };
        let activity = steps.begin(Kind::Verb(verb.to_owned()), work);
        activity.attach_handle(&Handle::new(handle).unwrap());
        activity
    };
    let (land, test) = (begin("land", "L-1"), begin("test", "T-2"));
    let rust = {
        let _entered = land.enter();
        crate::checks::cargo_runner(&lease.path, "rust", "out", true)
    };
    std::thread::scope(|scope| {
        let build = scope.spawn(|| {
            let _entered = test.enter();
            let size = disk::Size::Logical;
            f.trees
                .prepare_build_with_headroom(&lease.tree, 10, true, size, &|| false)
        });
        while test.waits().is_empty() {
            assert!(!build.is_finished());
            std::thread::yield_now();
        }
        f.clock.advance(30.0);
        drop(rust);
        build.join().unwrap().unwrap();
    });
    assert!(!lease.path.join("out/compiled").exists());
    let waits = test.wait_intervals();
    let [wait] = waits["tree-cleanup"].as_slice() else {
        panic!("one wait: {waits:?}");
    };
    assert!((wait.at.seconds_since(wait.started) - 30.0).abs() < 1e-9);
    let what = &wait.what;
    assert!(
        what.starts_with("land L-1 (rust) before cleaning build outputs in tree-01"),
        "{what}"
    );
}
