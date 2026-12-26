//! A command that gives its outputs up while it waits for cores.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use ignite_core::capacity::Floor;
use ignite_core::fakes::FakeClock;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::{CommandSpec, Yields};

use super::super::SupervisedLauncher;
use crate::sched::{Grant, Limits, Scheduler};
use crate::steps::{Kind, Steps, Work};

/// Outputs that another command has when the cores first come.
struct Contended {
    scheduler: Arc<Scheduler>,
    /// The grants in the way, which end once the outputs have been given up.
    busy: Mutex<Vec<Grant>>,
    seen: Mutex<Vec<String>>,
}

impl Contended {
    fn note(&self, what: &str) -> usize {
        let held = self.scheduler.status().granted;
        let mut seen = self.seen.lock().unwrap();
        seen.push(format!("{what}, {held} cores"));
        seen.len()
    }
}

impl Yields for Contended {
    fn give_up(&self) {
        self.note("give up");
        for busy in self.busy.lock().unwrap().drain(..) {
            self.scheduler.release(&busy);
        }
    }

    fn take_back(&self) -> bool {
        self.note("take back") > 2
    }

    fn wait_for_turn(&self) -> bool {
        self.note("wait");
        true
    }
}

fn spec() -> CommandSpec {
    CommandSpec {
        args: vec!["cargo".to_owned(), "build".to_owned()],
        cwd: "/no-such-tree".into(),
        env: Vec::new(),
        class: Class::Land,
        cores: 4,
        resources: Vec::new(),
        grows: false,
        tree: None,
        ticket: None,
        hang_limit_s: None,
        reserve: None,
    }
}

/// The command holds no cores while it waits for its outputs, and gives up nothing when its
/// cores are free at once.
#[test]
fn a_command_never_holds_cores_while_it_waits_for_what_it_gave_up() {
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let limits = Limits {
        cores: 4,
        reserved: 0,
        tip_build: 0,
        floor: Floor::default(),
        one_session: false,
        resources: BTreeMap::new(),
    };
    let host = Arc::new(crate::sched::tests::FakeHost::default());
    let scheduler = Arc::new(Scheduler::new(limits, clock.clone(), host));
    let runs = ignite_core::test_files::temp_dir().join("yielding-runs");
    let launcher = SupervisedLauncher::new("/no-such-ignite".as_ref(), runs)
        .with_scheduler(Arc::clone(&scheduler));
    let steps = Steps::new(clock);
    let work = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = work.enter();
    let ask = |held: &Contended| {
        launcher
            .grant_yielding(&spec(), false, None, None, &|| false, Some(held))
            .unwrap()
    };

    let one = || launcher.grant(&spec(), false, None, None, &|| true);
    let busy: Vec<_> = std::iter::from_fn(one)
        .map(|granted| granted.grant)
        .collect();
    let held = Contended {
        scheduler: Arc::clone(&scheduler),
        busy: Mutex::new(busy),
        seen: Mutex::default(),
    };
    let granted = ask(&held);
    assert_eq!(
        *held.seen.lock().unwrap(),
        ["give up, 4 cores", "take back, 2 cores", "wait, 0 cores"]
    );
    drop(granted);

    held.seen.lock().unwrap().clear();
    drop(ask(&held));
    assert!(held.seen.lock().unwrap().is_empty());
}
