//! Space deleted beside a running build does not restore the room it has already written into.

use super::*;

/// A build that holds 10 GB from 30 GB free has written 8 GB (22 free) when a cleanup deletes
/// 8 GB of old outputs. It has 2 GB left to write, so a build that needs 25 GB fits in the
/// 30 GB free. Reading only the free space, it would seem to have written nothing.
#[test]
fn room_deleted_beside_a_running_build_is_not_reserved_again() {
    let room = FakeRoom::new(&[Some(22 * GB), Some(30 * GB)]);
    let f = with_room("room-released", false, &room);
    f.manager.hold_other_build();
    f.manager.seed_growth("tests", &[20 * GB, 20 * GB]);
    reserve_held(&f, 10 * GB, 30 * GB);

    f.manager.releasing(&f.dir, &mut || {});
    assert_eq!(room.reads(), 2);

    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), 0);
}

/// The 2 GB the running build may still write stays held: a build that needs 30 GB waits for it
/// on the same disk, until more room appears.
#[test]
fn what_a_running_build_has_yet_to_write_stays_reserved_after_a_cleanup() {
    let room = FakeRoom::new(&[Some(22 * GB), Some(30 * GB), Some(30 * GB), Some(40 * GB)]);
    let f = with_room("room-released-short", false, &room);
    f.manager.hold_other_build();
    f.manager.seed_growth("tests", &[24 * GB, 24 * GB]);
    reserve_held(&f, 10 * GB, 30 * GB);
    f.manager.releasing(&f.dir, &mut || {});

    let result = f.manager.ensure(&tree(), "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(room.pauses(), pauses_per_reading());
}

impl Fixture {
    /// Makes each build of a gated fixture run until nobody wants it any more. The function
    /// returned waits until that many builds have started.
    pub(crate) fn run_until_unwanted(&self) -> impl Fn(usize) + use<> {
        let launcher = Arc::clone(&self.launcher);
        launcher.with(|s| s.ends_unwanted = true);
        move |builds| launcher.wait_for(|s| s.builds == builds)
    }
}
