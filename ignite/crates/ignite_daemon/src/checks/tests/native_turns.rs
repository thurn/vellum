//! A host runs one scheduled native sweep at a time. A large matrix that started early used to
//! hold that slot for hours while later daily sweeps waited, and each resume ran every check
//! again. Now a sweep that has had its turn yields to another due family and later resumes on
//! its pin from the checks that already passed there with the same inputs.

use super::*;

use crate::main::NativeSweep;
use ignite_core::fakes::FakeClock;
use ignite_core::protocol::hub::MachineRegister;
use ignite_core::tipround::native::{
    Coverage, RESERVE_AFTER_S, Request, STALLED_CORES, Schedule, TURN_S,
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

/// The fake launcher leaves a check without a verdict in place of a stop before it ran.
fn stopped_if_incomplete(mut report: Request) -> Request {
    if let Request::Report {
        incomplete: Some(_),
        stopped,
        finished,
        ..
    } = &mut report
    {
        (*stopped, *finished) = (true, false);
    }
    report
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
        let report = world.checks.native_report(&ctx, &tree(), job, true);
        stopped_if_incomplete(report.unwrap())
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
        NativeSweep::yielding(&at(start + TURN_S - 1.), running, None, true)
            .unwrap()
            .is_none()
    );
    let later = start + 600.;
    let both = [schedule("matrix"), schedule("daily")];
    candidate_round::publish_schedules(&hub, &policy, &both, due.plus_seconds(later)).unwrap();
    let turn = start + TURN_S;
    // A command under way when the turn ends finishes first, and the next one is stopped.
    let yields = |began: f64| {
        NativeSweep::yielding(&at(turn), running, Some(due.plus_seconds(began)), true).unwrap()
    };
    assert!(yields(turn - 420.).is_none());
    let yielded = yields(turn).unwrap();
    assert!(matches!(&yielded, Request::Claim { yielding: Some(f), .. } if f == "matrix"));
    // A one-check sweep runs to its end: its turn would cost a corpus run everything it had done. A matrix still yields, as it resumes from its passes.
    let single = Coverage {
        total: 1,
        ..running.clone()
    };
    assert!(
        NativeSweep::yielding(&at(turn), &single, None, true)
            .unwrap()
            .is_none()
    );
    let matrix = Coverage {
        total: 3,
        ..running.clone()
    };
    assert!(
        NativeSweep::yielding(&at(turn), &matrix, None, true)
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

/// The check that failed in an earlier attempt runs first, so the hub learns of its repair in
/// the first command of a long matrix, and the report says that it passed.
#[test]
fn a_check_that_failed_before_runs_first_and_reports_its_repair() {
    let world = turns_world();
    let pin = Commit::new("abc1234").unwrap();
    world.git.set_tip("master", pin.clone());
    let mut hub = hub(&world);
    let claim = Request::Claim {
        master: pin,
        yielding: None,
    };
    let now = Timestamp::EPOCH.plus_seconds(RESERVE_AFTER_S);
    let mut job = native::apply(&mut hub, &world.ctx.machine, &claim, now)
        .unwrap()
        .job
        .unwrap();
    job.failure = Some("matrix:c".into());
    let ctx = at(&world, RESERVE_AFTER_S + 60.);
    let report = world.checks.native_report(&ctx, &tree(), &job, true);
    assert!(matches!(
        report.unwrap(),
        Request::Report { repaired: true, .. }
    ));
    let runs = world.launcher.runs.lock().unwrap();
    let first = runs.iter().find(|spec| spec.args[0] == "runner").unwrap();
    assert_eq!(first.args[1], "matrix:c");
}

/// The command that spends the budget finishes, no other starts, and the next run goes on from
/// there. `client-corpus` ran for 474 minutes of one day in December 2026 on a budget of 30.
#[test]
fn a_sweep_stops_once_a_command_has_spent_its_budget() {
    let manifest = r#"
[family.matrix]
kind="regression"
adapter="jsonl"
platforms=["macos"]
native_tier="scheduled"
native_per_check=true
list="lister matrix"
run="runner {checks}"
inputs=["src"]
"#;
    let mut world = world(manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = ["a", "b", "c"]
        .map(|check| format!("{{\"check\":\"matrix:{check}\"}}\n"))
        .concat();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let mut job = Coverage::new(
        Schedule {
            cpu_minutes: Some(1.0.try_into().unwrap()),
            ..schedule("matrix")
        },
        Timestamp::EPOCH,
    );
    job.target = Some(Commit::new("abc1234").unwrap());
    job.cursor = Some("matrix:a".parse().unwrap());
    world
        .launcher
        .runner_usage
        .lock()
        .unwrap()
        .push_back(Usage {
            cpu_s: 61.0,
            ..Usage::default()
        });
    let ctx = at(&world, RESERVE_AFTER_S);
    let report = world.checks.native_report(&ctx, &tree(), &job, true);
    let Request::Report {
        passed,
        total,
        incomplete,
        cursor,
        cpu_ms,
        finished,
        ..
    } = report.unwrap()
    else {
        panic!("expected a report");
    };
    assert_eq!(world.launcher.commands("runner"), [["runner", "matrix:b"]]);
    assert_eq!((passed, total, cpu_ms), (1, 3, 61_000));
    assert_eq!(cursor, Some("matrix:b".parse().unwrap()));
    assert_eq!((incomplete, finished), (None, false));
}

/// A sweep goes on from the check after its last result and wraps around, after the checks with
/// an open repair.
#[test]
fn a_sweep_starts_after_its_last_result_and_tries_open_repairs_first() {
    let world = turns_world();
    let sweep = |cursor: Option<&str>, retry: &[&str]| {
        let mut job = Coverage::new(schedule("matrix"), Timestamp::EPOCH);
        job.target = Some(Commit::new("abc1234").unwrap());
        job.cursor = cursor.map(|c| c.parse().unwrap());
        job.retry = retry.iter().map(|c| c.parse().unwrap()).collect();
        world.launcher.runs.lock().unwrap().clear();
        let ctx = at(&world, RESERVE_AFTER_S);
        let report = world.checks.native_report(&ctx, &tree(), &job, true);
        let Request::Report {
            cursor,
            finished,
            cleared,
            ..
        } = report.unwrap()
        else {
            panic!("expected a report");
        };
        let runs = world.launcher.runs.lock().unwrap();
        let asked: Vec<String> = runs
            .iter()
            .filter(|spec| spec.args[0] == "runner")
            .flat_map(|spec| spec.args[1..].to_vec())
            .collect();
        let cleared: Vec<String> = cleared.iter().map(ToString::to_string).collect();
        (asked, cursor.map(|c| c.to_string()), finished, cleared)
    };
    let (asked, cursor, finished, cleared) = sweep(Some("matrix:a"), &["matrix:c", "matrix:gone"]);
    assert_eq!(asked, ["matrix:c", "matrix:b", "matrix:a"]);
    // It went all the way around, back to where it started.
    assert_eq!((cursor.as_deref(), finished), (Some("matrix:a"), true));
    assert_eq!(cleared, ["matrix:c", "matrix:gone"]);
}

#[test]
fn two_overdue_families_retry_in_turn_when_a_landing_releases_the_only_tree() {
    use crate::land::env::MachineTrees;
    use crate::steps::{Kind, Work};
    use ignite_core::ids::Handle;
    use ignite_core::traits::Reserve;

    let world = turns_world();
    let mut hub = hub(&world);
    let policy = Policy::from_config(&world.ctx.config);
    let both = [schedule("matrix"), schedule("daily")];
    candidate_round::publish_schedules(&hub, &policy, &both, Timestamp::EPOCH).unwrap();
    let f = crate::trees::tests::Fixture::with_landing(0, 1, 1);
    let mut source = FakeTrees::new(&world.dir, &[]);
    source.head = f.tip();
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        source,
    );
    let sweep = NativeSweep::new(
        checks,
        Arc::new(MachineTrees {
            trees: f.trees.clone(),
        }),
    );
    let claim = Request::Claim {
        master: f.tip(),
        yielding: None,
    };
    let landing = f.trees.lease_landing("land", &f.tip()).unwrap().unwrap();
    let mut lost = None;
    for (turn, family) in ["daily", "matrix", "daily", "matrix"]
        .into_iter()
        .enumerate()
    {
        let ctx = at(&world, RESERVE_AFTER_S + turn as f64 * 300.);
        let now = ctx.clock.now();
        let reply = native::apply(&mut hub, &ctx.machine, &claim, now).unwrap();
        assert!(reply.reserve);
        let job = reply.job.unwrap();
        assert_eq!(job.schedule.family, family);
        assert_eq!(job.due, Timestamp::EPOCH);
        assert_eq!(job.verified, None);
        if turn == 2 {
            assert!(native::apply(&mut hub, &ctx.machine, lost.as_ref().unwrap(), now).is_err());
            f.trees
                .release_landing(&landing.tree, Some(&f.tip()))
                .unwrap();
        }
        let id = format!("N-{}", turn + 1);
        f.record_handle(&id, "running");
        let work =
            crate::steps::global().begin(Kind::Verb(NativeSweep::NAME.into()), Work::default());
        work.attach_handle(&Handle::new(id).unwrap());
        let report = {
            let _entered = work.enter();
            sweep.report(&ctx, &job, true).unwrap()
        };
        work.finish();
        if turn < 2 {
            assert_eq!(counts(&report), (0, 0, false));
            assert!(world.launcher.runs.lock().unwrap().is_empty());
            assert_eq!(
                f.trees.row(&landing.tree).unwrap().ticket.as_deref(),
                Some("land")
            );
            lost.get_or_insert_with(|| report.clone());
        } else {
            assert!(counts(&report).2, "{report:?}");
        }
        native::apply(&mut hub, &ctx.machine, &report, now).unwrap();
    }
    for row in native::active(&hub).unwrap() {
        assert_eq!(row.verified, Some(f.tip()));
    }
    for command in world.launcher.runs.lock().unwrap().iter() {
        assert!((1..=STALLED_CORES).contains(&command.cores));
        assert_eq!(command.reserve, Some(Reserve::Sweep));
    }
}

#[test]
fn a_failed_listing_build_reports_the_compiler_error_and_retries_on_repaired_master() {
    use ignite_core::traits::BuildResult;
    let manifest = r#"
[product.binary]
build = "builder"
inputs = ["src"]
outputs = ["out"]

[family.matrix]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
native_tier = "scheduled"
needs = ["binary"]
list = "lister matrix"
run = "runner {checks}"
inputs = ["src"]
"#;
    let mut world = world(manifest, &[], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let mut hub = hub(&world);
    let ctx = at(&world, RESERVE_AFTER_S);
    let now = ctx.clock.now();
    let claim = |master| Request::Claim {
        master,
        yielding: None,
    };
    let first = native::apply(
        &mut hub,
        &ctx.machine,
        &claim(Commit::new("abc1234").unwrap()),
        now,
    )
    .unwrap()
    .job
    .unwrap();
    let output = world.dir.join("build.log");
    fs::write(
        &output,
        "error[E0425]: cannot find value `size`\n\
         error: could not compile `binary`\n\
         DEBUG cargo::core::compiler::fingerprint: fingerprint at: out\n",
    )
    .unwrap();
    world.builds.script(
        &tree(),
        "binary",
        BuildResult::Failed {
            output,
            usage: Usage::default(),
        },
    );
    let failed = world
        .checks
        .native_report(&ctx, &tree(), &first, true)
        .unwrap();
    assert_eq!(counts(&failed), (0, 0, false), "{failed:?}");
    native::apply(&mut hub, &ctx.machine, &failed, now).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    let reason = row.unfinished.unwrap();
    assert!(
        reason.contains("binary") && reason.contains("error[E0425]: cannot find value"),
        "{reason}"
    );
    assert!(!reason.contains("fingerprint"));
    assert_eq!(row.failure, Some(reason));
    assert_eq!(row.verified, None);

    let repaired = Commit::new("def5678").unwrap();
    let retry = native::apply(
        &mut hub,
        &ctx.machine,
        &claim(repaired.clone()),
        row.next_try,
    )
    .unwrap()
    .job
    .unwrap();
    assert_eq!(retry.target.as_ref(), Some(&repaired));
    let mut source = FakeTrees::new(&world.dir, &[]);
    source.head = repaired.clone();
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    world.builds.script(&tree(), "binary", BuildResult::Current);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"matrix:new"}"#.into();
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        source,
    );
    let done = checks.native_report(&ctx, &tree(), &retry, true).unwrap();
    assert_eq!(counts(&done), (1, 1, true), "{done:?}");
    native::apply(&mut hub, &ctx.machine, &done, row.next_try).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert_eq!(row.verified, Some(repaired));
    assert_eq!(row.unfinished, None);
}

/// On cygnus in December 2026, the `list` command of `oracle-nightly` was killed at its
/// 900-second hang limit. The report did not say the pin was at fault, so the sweep kept its
/// commit for a day after master had the faster listing. A failed listing now moves the sweep.
#[test]
fn a_failed_listing_moves_the_sweep_to_master() {
    let world = turns_world();
    let mut hub = hub(&world);
    let ctx = at(&world, RESERVE_AFTER_S);
    let now = ctx.clock.now();
    let claim = |hub: &mut rusqlite::Connection, master: &str, at| {
        let master = Commit::new(master).unwrap();
        let claim = Request::Claim {
            master,
            yielding: None,
        };
        let reply = native::apply(hub, &ctx.machine, &claim, at).unwrap();
        reply.job.unwrap()
    };
    let first = claim(&mut hub, "abc1234", now);
    *world.launcher.list_exit.lock().unwrap() = 1;
    let failed = world
        .checks
        .native_report(&ctx, &tree(), &first, true)
        .unwrap();
    assert_eq!(counts(&failed), (0, 0, false), "{failed:?}");
    native::apply(&mut hub, &ctx.machine, &failed, now).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert!(row.unfinished.unwrap().contains("`list` command failed"));

    let retry = claim(&mut hub, "def5678", row.next_try);
    assert_eq!(retry.target, Commit::new("def5678").ok());
}

/// On cygnus in December 2026, a `client-windows-test` sweep ran every build and command on one
/// core, and its 90-minute turn ended just after the fourth suite had compiled. After an attempt
/// without progress, a sweep now gets more cores for both.
#[test]
fn a_stalled_sweep_runs_and_builds_on_more_cores() {
    let manifest = r#"
[product.binary]
build = "make binary"
inputs = ["src"]
outputs = ["out"]
[family.matrix]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
native_tier = "scheduled"
needs = ["binary"]
list = "lister matrix"
run = "runner {checks}"
inputs = ["src"]
"#;
    let cores = |stalled: bool| {
        let mut world = world(manifest, &[], FakeHistory::default());
        *world.launcher.listing.lock().unwrap() = r#"{"check":"matrix:a"}"#.into();
        world.ctx.config.candidate.enabled = true;
        world.ctx.config.gate.zero_extra_builds = true;
        let ctx = at(&world, RESERVE_AFTER_S);
        let mut job = Coverage::new(schedule("matrix"), Timestamp::EPOCH);
        job.stalled = stalled;
        job.target = Some(Commit::new("abc1234").unwrap());
        let steps = crate::steps::Steps::new(ctx.clock.clone());
        let kind = crate::steps::Kind::Verb(NativeSweep::NAME.into());
        let activity = steps.begin(kind, crate::steps::Work::default());
        let _entered = activity.enter();
        let report = world
            .checks
            .native_report(&ctx, &tree(), &job, true)
            .unwrap();
        assert_eq!(counts(&report), (1, 1, true), "{report:?}");
        let runs = world.launcher.runs.lock().unwrap();
        let of = |name: &str| runs.iter().find(|s| s.args[0] == name).unwrap().cores;
        let build = world.builds.requests_for().pop().unwrap().1.sweep();
        (of("lister"), of("runner"), build)
    };
    assert_eq!(cores(false), (1, 1, Some(1)));
    assert_eq!(cores(true), (1, STALLED_CORES, Some(STALLED_CORES)));
}

/// On cygnus in December 2026 a sweep that was not overdue ran as idle work inside the loop
/// that starts sweeps. It waited for cores for 53 minutes, and four sweeps a day overdue could
/// not start. Idle work now makes way inside its turn, but only for an overdue sweep.
#[test]
fn a_sweep_running_as_idle_work_makes_way_for_an_overdue_one() {
    let world = turns_world();
    let pin = Commit::new("abc1234").unwrap();
    world.git.set_tip("master", pin.clone());
    let mut hub = hub(&world);
    let policy = Policy::from_config(&world.ctx.config);
    let machine = &world.ctx.machine;
    // `matrix` is due from the start. `daily` joins later, so it is the less late of the two.
    let joined = RESERVE_AFTER_S - 120.;
    let both = [schedule("matrix"), schedule("daily")];
    let at_s = |seconds: f64| Timestamp::EPOCH.plus_seconds(seconds);
    candidate_round::publish_schedules(&hub, &policy, &both, at_s(joined)).unwrap();
    let claim = Request::Claim {
        master: pin.clone(),
        yielding: Some("matrix".into()),
    };
    let reply = native::apply(&mut hub, machine, &claim, at_s(joined)).unwrap();
    assert!(!reply.reserve);
    let ctx = at(&world, joined);
    let request = NativeSweep::request(&ctx, &reply.job.unwrap(), reply.reserve);
    let (idle, reserve) = NativeSweep::assignment(&request).unwrap();
    assert_eq!((idle.schedule.family.as_str(), reserve), ("daily", false));

    let mut asks = |seconds: f64| {
        let ctx = at(&world, seconds);
        let step = Some(at_s(joined));
        // On the tip reserve, the same sweep would keep its turn.
        assert_eq!(
            NativeSweep::yielding(&ctx, &idle, step, true).unwrap(),
            None
        );
        let ask = NativeSweep::yielding(&ctx, &idle, step, false)
            .unwrap()
            .unwrap();
        native::apply(&mut hub, machine, &ask, at_s(seconds)).unwrap()
    };
    // `matrix` is due but not yet overdue, so the idle sweep keeps running.
    assert_eq!(asks(RESERVE_AFTER_S - 1.).job, None);
    let overdue = asks(RESERVE_AFTER_S);
    assert!(overdue.reserve);
    let job = overdue.job.unwrap();
    assert_eq!(job.schedule.family, "matrix");
    let request = NativeSweep::request(&ctx, &job, true);
    assert_eq!(NativeSweep::assignment(&request), Some((job, true)));
}

/// Beside a release train's round, a sweep that is only due stays unclaimed and an overdue one
/// still starts.
#[test]
fn only_an_overdue_sweep_starts_while_a_train_verifies() {
    let world = turns_world();
    let pin = Commit::new("abc1234").unwrap();
    let machine = &world.ctx.machine;
    let mut trained = hub(&world);
    let mut claims = |seconds: f64, train: bool| {
        let ask = NativeSweep::first(pin.clone(), train);
        native::apply(
            &mut trained,
            machine,
            &ask,
            Timestamp::EPOCH.plus_seconds(seconds),
        )
        .unwrap()
        .job
        .map(|job| job.schedule.family)
    };
    assert_eq!(claims(RESERVE_AFTER_S - 1., true), None);
    assert_eq!(claims(RESERVE_AFTER_S, true).as_deref(), Some("matrix"));
    // Without a train, the sweep starts as soon as it is due.
    let mut hub = hub(&world);
    let ask = NativeSweep::first(pin, false);
    let due = Timestamp::EPOCH.plus_seconds(RESERVE_AFTER_S - 1.);
    assert!(
        native::apply(&mut hub, machine, &ask, due)
            .unwrap()
            .job
            .is_some()
    );
}
