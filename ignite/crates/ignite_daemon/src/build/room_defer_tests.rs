//! A build in a cloud checkout that is short of space waits for the check that reads the checkout
//! and then builds, where it used to fail as if the machine were broken.

use super::*;

use std::sync::atomic::{AtomicU64, Ordering};

use ignite_core::ids::{Handle, SessionId};

use crate::steps::{Activity, Kind, Steps, Work};
use crate::trees::CommandOwner;

/// Under half of the checkout's 10 GB headroom, so that a build beside a reader does not start.
const SHORT: u64 = 4_800_000_000;
/// How long a build waits before it is deferred, and how long it is deferred at most.
const FIRST_S: f64 = 30.0;
const DEFERRED_S: f64 = 240.0;

/// Whatever a command holds while it uses the checkout.
type Reader = Box<dyn Send>;
/// Starts a command that uses the checkout.
type Starts = Box<dyn FnOnce(&BusyCheckout) -> Reader + Send>;

/// The lock of a command that no record names, such as a program left open in the checkout.
fn unnamed(path: &Path) -> Reader {
    let lock = crate::trees::command_lock(path).unwrap();
    lock.lock_shared().unwrap();
    Box::new(lock)
}

/// A verb of the session that works in the checkout.
fn verb(steps: &Steps, verb: &str, handle: &str) -> Arc<Activity> {
    let work = Work {
        session: Some(SessionId::new("s-1").unwrap()),
        ..Work::default()
    };
    let activity = steps.begin(Kind::Verb(verb.to_owned()), work);
    activity.attach_handle(&Handle::new(handle).unwrap());
    activity
}

/// A checkout with a build of an older commit, and a check that reads it.
struct BusyCheckout {
    trees: crate::trees::tests::Fixture,
    tree: TreeId,
    /// The older build, which only a cleanup of the idle checkout deletes.
    old: PathBuf,
    reader: Mutex<Option<Reader>>,
    /// The seconds of waiting after which the check ends.
    reads_for: Mutex<f64>,
    /// The longest that the build may wait.
    limit: f64,
    /// A check that starts once the first has ended, before the build looks at the disk again,
    /// and the seconds of waiting after which it ends.
    next: Mutex<Option<(Starts, f64)>>,
    /// The free space once the older build is gone.
    freed: AtomicU64,
    waited: Mutex<f64>,
    /// Runs at each pause of a deferred build.
    deferred: Mutex<Option<Box<dyn Fn() + Send>>>,
}

impl BusyCheckout {
    fn new(reads_for: f64, freed: u64) -> Arc<Self> {
        Self::beside(reads_for, freed, FIRST_S + DEFERRED_S, |checkout| {
            unnamed(&checkout.trees.repo)
        })
    }

    /// A checkout whose `reader` ends after `reads_for` seconds of a build's waiting, which may
    /// last `limit` seconds.
    fn beside(
        reads_for: f64,
        freed: u64,
        limit: f64,
        reader: impl FnOnce(&Self) -> Reader,
    ) -> Arc<Self> {
        let trees = crate::trees::tests::Fixture::checkout_only_with_headroom(1, 10 * GB);
        let lease = trees.lease("T.1", false);
        let compiled = &trees.trees.config().compiled_outputs;
        compiled.set(["target".to_owned()].into());
        let old = lease.path.join("target/debug/deps/libold.rlib");
        fs::create_dir_all(lease.path.join("target/debug/.fingerprint")).unwrap();
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::write(&old, "compiled").unwrap();
        let checkout = Self {
            trees,
            tree: lease.tree,
            old,
            reader: Mutex::default(),
            reads_for: Mutex::new(reads_for),
            limit,
            next: Mutex::default(),
            freed: freed.into(),
            waited: Mutex::default(),
            deferred: Mutex::default(),
        };
        let reader = reader(&checkout);
        *lock(&checkout.reader) = Some(reader);
        Arc::new(checkout)
    }

    /// A checkout used by the Clippy check of a landing, which is returned with it.
    fn beside_clippy(reads_for: f64, limit: f64) -> (Arc<Self>, Arc<Activity>) {
        let mut land = None;
        let checkout = Self::beside(reads_for, 40 * GB, limit, |checkout| {
            let activity = verb(&checkout.steps(), "land", "L-2");
            let clippy = checkout.clippy(&activity);
            land = Some(activity);
            clippy
        });
        (checkout, land.unwrap())
    }

    fn steps(&self) -> Steps {
        Steps::new(self.trees.clock.clone())
    }

    /// Clippy, a check of the landing `land`, which compiles in a directory of its own.
    fn clippy(&self, land: &Arc<Activity>) -> Reader {
        Box::new(crate::checks::RunningAdapter::start(
            &self.trees.repo,
            "ignite-clippy",
            "clippy",
            land.clone(),
        ))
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
        let mut reader = lock(&self.reader);
        if reader.is_none()
            && let Some((next, reads_for)) = lock(&self.next).take()
        {
            *reader = Some(next(self));
            *lock(&self.reads_for) = reads_for;
        }
        Some(if self.old.exists() {
            SHORT
        } else {
            self.freed.load(Ordering::SeqCst)
        })
    }

    fn pause(&self, how_long: std::time::Duration) {
        let mut waited = lock(&self.waited);
        *waited += how_long.as_secs_f64();
        assert!(*waited <= self.limit, "the build kept waiting");
        self.trees.clock.advance(how_long.as_secs_f64());
        if *waited >= *lock(&self.reads_for) {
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

/// The build of Ignite's tests was refused after 270 seconds beside the Clippy check of its own
/// landing, which then ran its whole gate again.
#[test]
fn a_build_waits_for_a_check_of_its_landing_for_as_long_as_the_check_runs() {
    let (checkout, land) = BusyCheckout::beside_clippy(1000.0, 1001.0);
    let f = checkout.manager();
    let old = checkout.old.clone();
    // Nothing is deleted under the check.
    *lock(&checkout.deferred) = Some(Box::new(move || assert!(old.is_file())));
    let _entered = land.enter();

    let result = f.manager.ensure(&checkout.tree, "tests", &[]);

    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(f.launcher.builds().len(), 1);
    assert!((checkout.waited() - 1000.0).abs() < 1.0);
    assert!(!checkout.old.exists());
}

#[test]
fn a_build_waits_for_another_build_for_as_long_as_that_runs() {
    let checkout = BusyCheckout::beside(1000.0, 40 * GB, 1001.0, |checkout| {
        let path = &checkout.trees.repo;
        let lock = crate::trees::command_lock(path).unwrap();
        lock.lock_shared().unwrap();
        let progress = Arc::new(crate::build::BuildProgress::new(None));
        let owner = CommandOwner::new("the build of lint".to_owned(), progress);
        let trees = &checkout.trees.trees;
        Box::new(trees.hold_command_lock(path, lock, Some(owner)))
    });
    let f = checkout.manager();

    let result = f.manager.ensure(&checkout.tree, "tests", &[]);

    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(f.launcher.builds().len(), 1);
    assert!((checkout.waited() - 1000.0).abs() < 1.0);
}

#[test]
fn a_check_that_starts_as_the_first_reader_ends_defers_the_build_again() {
    let (checkout, land) = BusyCheckout::beside_clippy(400.0, 1001.0);
    let f = checkout.manager();
    let second = land.clone();
    let starts: Starts = Box::new(move |checkout| checkout.clippy(&second));
    *lock(&checkout.next) = Some((starts, 1000.0));
    let _entered = land.enter();

    let result = f.manager.ensure(&checkout.tree, "tests", &[]);

    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(f.launcher.builds().len(), 1);
    assert!((checkout.waited() - 1000.0).abs() < 1.0);
}

/// A program that someone keeps open with `ignite run` may never end.
#[test]
fn a_raw_run_that_outlasts_the_deferral_refuses_the_build() {
    let limit = FIRST_S + DEFERRED_S;
    let checkout = BusyCheckout::beside(f64::INFINITY, 40 * GB, limit, |checkout| {
        let run = verb(&checkout.steps(), "run", "R-1");
        checkout.clippy(&run)
    });
    let f = checkout.manager();

    let text = failure(f.manager.ensure(&checkout.tree, "tests", &[]));

    assert!(text.starts_with(NOT_STARTED), "{text}");
    assert!(text.contains("waited 240 seconds for run R-1"), "{text}");
    assert!(f.launcher.builds().is_empty());
}

#[test]
fn a_deferred_build_that_does_not_compile_fails_with_the_compiler_error() {
    let (checkout, land) = BusyCheckout::beside_clippy(1000.0, 1001.0);
    let f = checkout.manager();
    f.launcher
        .with(|state| state.fail_with.push_back("compile error".into()));
    let _entered = land.enter();

    let text = failure(f.manager.ensure(&checkout.tree, "tests", &[]));

    assert!(text.contains("compile error"), "{text}");
    assert!(!text.contains(NOT_STARTED), "{text}");
    assert_eq!(f.launcher.builds().len(), 1);
}

#[test]
fn a_stopped_deferred_build_holds_nothing_and_leaves_the_check_running() {
    let (checkout, land) = BusyCheckout::beside_clippy(f64::INFINITY, 1001.0);
    let f = checkout.manager();
    let slots = checkout.trees.trees.build_slots().free;
    let waiter = verb(&checkout.steps(), "land", "L-3");
    let (stops, pauses) = (waiter.clone(), AtomicU64::new(0));
    *lock(&checkout.deferred) = Some(Box::new(move || {
        if pauses.fetch_add(1, Ordering::SeqCst) == 2000 {
            stops.request_stop().unwrap();
        }
    }));

    let text = {
        let _entered = waiter.enter();
        failure(f.manager.ensure(&checkout.tree, "tests", &[]))
    };

    assert!(text.starts_with(NOT_STARTED), "{text}");
    assert!(text.contains("stopped waiting"), "{text}");
    assert!(f.launcher.builds().is_empty());
    assert!(lock(&checkout.reader).is_some());
    assert!(checkout.old.is_file());
    assert_eq!(checkout.trees.trees.build_slots().free, slots);
    assert_eq!(f.manager.reserved_bytes(), 0);
    assert_eq!(f.manager.waiting_for_room(), 0);

    // Stopping the check in its turn frees the checkout for the next build.
    lock(&checkout.reader).take();
    *lock(&checkout.deferred) = None;
    let _entered = land.enter();
    let result = f.manager.ensure(&checkout.tree, "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
}
