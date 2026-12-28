//! A build in a cloud checkout that is short of space waits for the check that reads the checkout
//! and then builds, where it used to fail as if the machine were broken.

use super::*;

use std::sync::atomic::{AtomicU64, Ordering};

use crate::steps::{Kind, Steps, Work};

/// Under half of the checkout's 10 GB headroom, so that a build beside a reader does not start.
const SHORT: u64 = 4_800_000_000;
/// How long a build waits before it is deferred, and how long it is deferred at most.
const FIRST_S: f64 = 30.0;
const DEFERRED_S: f64 = 240.0;

/// A checkout with a build of an older commit, and a check that reads it.
struct BusyCheckout {
    trees: crate::trees::tests::Fixture,
    tree: TreeId,
    /// The older build, which only a cleanup of the idle checkout deletes.
    old: PathBuf,
    reader: Mutex<Option<fs::File>>,
    /// The seconds of waiting after which the check ends.
    reads_for: f64,
    /// The free space once the older build is gone.
    freed: AtomicU64,
    waited: Mutex<f64>,
    /// Runs at each pause of a deferred build.
    deferred: Mutex<Option<Box<dyn Fn() + Send>>>,
}

impl BusyCheckout {
    fn new(reads_for: f64, freed: u64) -> Arc<Self> {
        let trees = crate::trees::tests::Fixture::checkout_only_with_headroom(1, 10 * GB);
        let lease = trees.lease("T.1", false);
        let compiled = &trees.trees.config().compiled_outputs;
        compiled.set(["target".to_owned()].into());
        let old = lease.path.join("target/debug/deps/libold.rlib");
        fs::create_dir_all(lease.path.join("target/debug/.fingerprint")).unwrap();
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::write(&old, "compiled").unwrap();
        let reader = crate::trees::command_lock(&lease.path).unwrap();
        reader.lock_shared().unwrap();
        Arc::new(Self {
            trees,
            tree: lease.tree,
            old,
            reader: Mutex::new(Some(reader)),
            reads_for,
            freed: freed.into(),
            waited: Mutex::default(),
            deferred: Mutex::default(),
        })
    }

    fn manager(self: &Arc<Self>) -> Fixture {
        let git = fixture("deferred-build-inputs", false).git;
        let mut f = manager_in_tree(self.tree.clone(), self.trees.repo.clone(), git, false);
        let manager = Arc::try_unwrap(f.manager).ok().unwrap();
        f.manager = Arc::new(manager.with_room(self.clone()));
        f.manager.attach_trees(&self.trees.trees);
        f
    }

    fn waited(&self) -> f64 {
        *lock(&self.waited)
    }
}

impl DiskRoom for BusyCheckout {
    fn available(&self, _: &Path) -> Option<u64> {
        Some(if self.old.exists() {
            SHORT
        } else {
            self.freed.load(Ordering::SeqCst)
        })
    }

    fn pause(&self, how_long: std::time::Duration) {
        let mut waited = lock(&self.waited);
        *waited += how_long.as_secs_f64();
        assert!(*waited <= FIRST_S + DEFERRED_S, "the build kept waiting");
        self.trees.clock.advance(how_long.as_secs_f64());
        if *waited >= self.reads_for {
            lock(&self.reader).take();
        }
        if *waited > FIRST_S
            && let Some(deferred) = &*lock(&self.deferred)
        {
            deferred();
        }
    }
}

fn failure(result: BuildResult) -> String {
    let BuildResult::Failed { output, .. } = result else {
        panic!("{result:?}");
    };
    fs::read_to_string(output).unwrap()
}

#[test]
fn a_build_deferred_for_a_reader_builds_once_after_it_and_holds_nothing_up_meanwhile() {
    let checkout = BusyCheckout::new(100.0, 40 * GB);
    let f = checkout.manager();
    let steps = Steps::new(checkout.trees.clock.clone());
    let activity = steps.begin(Kind::Verb("test".to_owned()), Work::default());
    let entered = activity.enter();

    let looks = Arc::new(AtomicU64::new(0));
    let (seen, manager, trees) = (
        looks.clone(),
        f.manager.clone(),
        checkout.trees.trees.clone(),
    );
    let (path, work) = (checkout.trees.repo.clone(), activity.clone());
    let slots = trees.build_slots().free;
    *lock(&checkout.deferred) = Some(Box::new(move || {
        seen.fetch_add(1, Ordering::SeqCst);
        // Other builds and checks may use the slot, the room and the outputs.
        assert_eq!(trees.build_slots().free, slots);
        assert_eq!(manager.reserved_bytes(), 0);
        let read = crate::build::Use::Read;
        let outputs = crate::build::try_outputs(&path, Some(&names(&["target"])), &read);
        assert!(outputs.unwrap().is_some());
        // The landing's own process learns of the deferral from this text.
        let waits = work.waits();
        assert!(waits.iter().any(|what| crate::build::awaits_reader(what)));
    }));

    let result = f.manager.ensure(&checkout.tree, "tests", &[]);

    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(f.launcher.builds().len(), 1);
    assert!(looks.load(Ordering::SeqCst) > 0);
    assert!((checkout.waited() - 100.0).abs() < 1.0);
    assert!(!checkout.old.exists());
    drop(entered);
    // Both waits, before and after the build was deferred, are recorded under one cause.
    let recorded = activity.waited_for("tree-cleanup").unwrap();
    assert!((recorded - 100.0).abs() < 1.0, "{recorded}");
}

#[test]
fn a_reader_that_outlasts_the_deferral_refuses_the_build() {
    let checkout = BusyCheckout::new(f64::INFINITY, 40 * GB);
    let f = checkout.manager();

    let text = failure(f.manager.ensure(&checkout.tree, "tests", &[]));

    assert!(text.starts_with(NOT_STARTED), "{text}");
    assert!(text.contains("waited 30 seconds for"), "{text}");
    assert!(text.contains("waited 240 seconds for"), "{text}");
    assert!((checkout.waited() - FIRST_S - DEFERRED_S).abs() < 1.0);
    assert!(checkout.old.is_file());
    assert!(f.launcher.builds().is_empty());
    assert_eq!(f.manager.waiting_for_room(), 0);
}

#[test]
fn a_shortage_that_outlasts_the_reader_refuses_the_build() {
    let checkout = BusyCheckout::new(100.0, 5 * GB);
    let f = checkout.manager();
    f.manager.seed_growth("tests", &[9 * GB, 9 * GB]);

    let text = failure(f.manager.ensure(&checkout.tree, "tests", &[]));

    assert!(text.starts_with(NOT_STARTED), "{text}");
    assert!(text.contains("needs 9.0 GB free"), "{text}");
    assert!((checkout.waited() - 100.0).abs() < 1.0);
    assert!(f.launcher.builds().is_empty());
    assert_eq!(f.manager.waiting_for_room(), 0);
}
