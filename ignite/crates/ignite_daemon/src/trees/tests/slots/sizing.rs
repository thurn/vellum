use super::*;

/// A recheck starts its build long after the last one in its landing tree ended. It used to walk
/// every output again first, and twice when less than one ceiling was free. It now starts from
/// the size measured when that build ended, and the end of the next build brings the ceiling
/// back into force.
#[test]
fn builds_share_one_measurement_until_a_build_ends() {
    for (has_headroom, size) in [(true, disk::Size::Private), (false, disk::Size::Logical)] {
        let f = Fixture::new(1, 1);
        let lease = f.lease("T.1", false);
        let prepare = || {
            f.trees
                .prepare_build_with_headroom(&lease.tree, 10, has_headroom, size, &|| false)
                .unwrap();
        };
        write(&lease.path, "out/first", "small");
        f.trees.measure_build(&lease.tree, None);
        prepare();
        // Bytes that only a new walk of the outputs could see.
        let second = lease.path.join("out/second");
        write(&lease.path, "out/second", "over the ceiling");
        prepare();
        assert!(second.is_file(), "the build measured the outputs again");

        f.trees.measure_build(&lease.tree, None);
        prepare();
        assert!(
            !second.exists(),
            "the tree kept outputs over its ceiling after a build ended"
        );

        // A cleanup changes what the tree holds, so the next build measures it.
        write(&lease.path, "out/second", "over the ceiling");
        prepare();
        assert!(!second.exists());
    }
}
