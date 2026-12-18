//! A host runs one scheduled native sweep at a time. A large matrix that started early used to
//! hold that slot for hours while later daily sweeps waited, and each resume ran every check
//! again. Now a sweep that has had its turn yields to another due family and later resumes on
//! its pin from the checks that already passed there with the same inputs.

use super::*;

use crate::main::NativeSweep;
use ignite_core::fakes::FakeClock;
use ignite_core::protocol::hub::MachineRegister;
use ignite_core::tipround::native::{
    Coverage, REPAIR_AFTER_S, RESERVE_AFTER_S, Request, Schedule, TURN_S,
};
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::{candidate_round, fleet, open_in_memory, tip_coverage::native};

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn schedule(family: &str) -> Schedule {
    Schedule {
        family: family.into(),
        platform: Os::Macos,
        host: Some("local".into()),
        hours: 24,
        cloud: false,
        reserved: false,
        cpu_minutes: None,
    }
}

/// How many runner commands ran `matrix:a` and `matrix:c`.
fn ran(world: &World) -> (usize, usize) {
    let runs = world.launcher.runs.lock().unwrap();
    let runs_of = |check: &str| {
        let runner = runs.iter().filter(|spec| spec.args[0] == "runner");
        runner
            .filter(|spec| spec.args.iter().any(|a| a == check))
            .count()
    };
    (runs_of("matrix:a"), runs_of("matrix:c"))
}

/// A report's passed and total counts, and whether it certifies the sweep.
fn counts(report: &Request) -> (u32, u32, bool) {
    let Request::Report {
        passed,
        total,
        failed,
        incomplete,
        ..
    } = report
    else {
        panic!("expected a report, not {report:?}");
    };
    (*passed, *total, failed.is_none() && incomplete.is_none())
}

/// An audit made `matrix:a` uncached. `matrix:b` is left unanswered on the first two turns, as
/// when a stop ends the sweep before it reaches that check.
fn turns_world() -> World {
    let mut history = FakeHistory::default();
    history.replies.insert(
        "matrix".into(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "matrix".into(),
            family_rate: 0.0,
            runs: None,
            checks: vec![CheckStats {
                last_result: None,
                check: CheckName::new("matrix:a").unwrap(),
                family: "matrix".into(),
                state: CheckState::Uncached,
                areas: Vec::new(),
                median_cost: None,
                unit: "cpu_s".into(),
            }],
        },
    );
    let family = |name: &str| {
        format!(
            "[family.{name}]\nkind=\"regression\"\nadapter=\"jsonl\"\nplatforms=[\"macos\"]\n\
             native_tier=\"scheduled\"\nlist=\"lister {name}\"\nrun=\"runner {{checks}}\"\n\
             inputs=[\"src\"]\n"
        )
    };
    let manifest = family("matrix") + &family("daily");
    let mut world = world(&manifest, &[], history);
    *world.launcher.listing.lock().unwrap() = ["matrix:a", "matrix:b", "matrix:c", "daily:a"]
        .map(|check| format!("{{\"check\":\"{check}\"}}\n"))
        .concat();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world
}

/// A hub where this machine, named `local`, owes the matrix from the start of time.
fn hub(world: &World) -> rusqlite::Connection {
    let hub = open_in_memory().unwrap();
    let register = MachineRegister {
        machine: world.ctx.machine.clone(),
        name: "local".into(),
        os: Os::Macos,
        cores: 4,
        memory_mb: 4096,
        families: Vec::new(),
        version: String::new(),
    };
    fleet::register(&hub, &register, Timestamp::EPOCH).unwrap();
    let policy = Policy::from_config(&world.ctx.config);
    let matrix = [schedule("matrix")];
    candidate_round::publish_schedules(&hub, &policy, &matrix, Timestamp::EPOCH).unwrap();
    hub
}

/// The world's context with its clock at `seconds` after the start of time.
fn at(world: &World, seconds: f64) -> Context {
    let mut ctx = world.ctx.clone();
    ctx.clock = Arc::new(FakeClock::new(Timestamp::EPOCH.plus_seconds(seconds)));
    ctx
}

/// Under fake time, an interrupted matrix with the earliest deadline yields its turn to a
/// daily sweep due later, then completes on its original pin with every check accounted for.
/// Only an exact-key pass is reused: a changed input and an uncached check run again, and a
/// report from a stale lease is refused.
#[test]
fn an_interrupted_matrix_yields_its_turn_to_a_later_deadline_and_resumes_on_its_pin() {
    let world = turns_world();
    let pin = Commit::new("abc1234").unwrap();
    world.git.set_tip("master", pin.clone());
    let mut hub = hub(&world);
    let due = Timestamp::EPOCH;
    let machine = &world.ctx.machine;
    let policy = Policy::from_config(&world.ctx.config);
    let at = |seconds: f64| at(&world, seconds);
    let apply = |hub: &mut rusqlite::Connection, request: &Request, seconds: f64| {
        native::apply(hub, machine, request, due.plus_seconds(seconds))
    };
    let claim = Request::Claim {
        master: pin.clone(),
        yielding: None,
    };
    let sweep = |job: &Coverage, seconds: f64| {
        let ctx = at(seconds);
        world
            .checks
            .native_report(&ctx, &tree(), job, true)
            .unwrap()
    };

    // The matrix's first turn passes `a` and `c` and leaves `b` unanswered.
    let start = RESERVE_AFTER_S;
    let first = apply(&mut hub, &claim, start).unwrap().job.unwrap();
    assert_eq!(first.target.as_ref(), Some(&pin));
    world.launcher.script("matrix:b", &[None, None, None]);
    let interrupted = sweep(&first, start + 60.);
    assert_eq!(counts(&interrupted), (2, 3, false));
    assert_eq!(ran(&world), (1, 1));

    // Inside its turn, the running sweep keeps the slot. A later deadline arrives.
    let running = &first;
    assert!(
        NativeSweep::yielding(&at(start + TURN_S - 1.), running)
            .unwrap()
            .is_none()
    );
    let later = start + 600.;
    let both = [schedule("matrix"), schedule("daily")];
    candidate_round::publish_schedules(&hub, &policy, &both, due.plus_seconds(later)).unwrap();
    let turn = start + TURN_S;
    let yielded = NativeSweep::yielding(&at(turn), running).unwrap().unwrap();
    assert!(matches!(&yielded, Request::Claim { yielding: Some(f), .. } if f == "matrix"));
    // A day overdue, a one-check sweep runs to its end: its turn would cost a corpus run
    // everything it had done. A matrix still yields, as it resumes from its passes.
    let single = Coverage {
        total: 1,
        ..running.clone()
    };
    assert!(
        NativeSweep::yielding(&at(REPAIR_AFTER_S), &single)
            .unwrap()
            .is_none()
    );
    let matrix = Coverage {
        total: 3,
        ..running.clone()
    };
    assert!(
        NativeSweep::yielding(&at(REPAIR_AFTER_S), &matrix)
            .unwrap()
            .is_some()
    );
    let daily = apply(&mut hub, &yielded, turn).unwrap().job.unwrap();
    assert_eq!(daily.schedule.family, "daily");
    assert_eq!(daily.due, due.plus_seconds(later));
    // The yielding sweep was stopped and reports what it had.
    apply(&mut hub, &interrupted, turn + 1.).unwrap();
    let report = sweep(&daily, turn + 400.);
    apply(&mut hub, &report, turn + 401.).unwrap();

    // The second matrix turn, after the inputs changed, keys `a` and `c` anew and runs them.
    let second = apply(&mut hub, &claim, turn + 402.).unwrap().job.unwrap();
    assert_eq!(second.schedule.family, "matrix");
    assert_eq!((second.target.as_ref(), second.due), (Some(&pin), due));
    assert_eq!(second.started, first.started);
    world
        .git
        .set_object("src", ignite_core::ids::Oid::new("b".repeat(40)).unwrap());
    world.launcher.script("matrix:b", &[None, None, None]);
    let stale = sweep(&first, turn + 403.);
    assert!(
        apply(&mut hub, &stale, turn + 404.).is_err(),
        "a stale lease cannot report"
    );
    world.launcher.script("matrix:b", &[None, None, None]);
    let again = sweep(&second, turn + 405.);
    assert_eq!(counts(&again), (2, 3, false));
    apply(&mut hub, &again, turn + 406.).unwrap();
    // The stale sweep and this turn both ran `a` and `c` at the new inputs.
    assert_eq!(ran(&world), (3, 2));

    // The third turn reuses `c`'s exact-key pass, runs the uncached `a` again, and finishes `b`.
    let third = apply(&mut hub, &claim, turn + 706.).unwrap().job.unwrap();
    assert_eq!(third.target.as_ref(), Some(&pin));
    let done = sweep(&third, turn + 707.);
    assert_eq!(counts(&done), (3, 3, true));
    assert_eq!(ran(&world), (4, 2));
    apply(&mut hub, &done, turn + 708.).unwrap();
    for row in native::active(&hub).unwrap() {
        assert_eq!(row.verified.as_ref(), Some(&pin), "{row:?}");
        assert_eq!((row.passed, row.total), (row.total, row.total));
    }
}
