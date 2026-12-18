//! Tip rounds that once kept `master` from moving for days in a replay of the real snapshot:
//! checks costed far above what their runs cost, checks of families no manifest declares,
//! buckets of fast mode run on one core, portable checks given to the slowest platform, and a
//! repair closed without landing that left its failure in place.

use crate::events::{CommitId, Logged, MachineId, TicketId};
use crate::scenario::{Limit, Never, Scenario};
use crate::snapshot::{CheckDay, TipRound};
use crate::time::SimTime;
use crate::world::{CommandSpec, Verb};

use super::tests::{Run, defect, ended, fixture, master, regression, unit_reads_core};

/// Every finished tip command: its spec, when it started and when it ended.
fn tip_commands(run: &Run) -> Vec<(CommandSpec, SimTime, SimTime)> {
    run.log
        .iter()
        .filter_map(|(at, what)| match what {
            Logged::CommandFinished { spec, started, .. } if spec.verb == Verb::Tip => {
                Some((spec.clone(), *started, *at))
            }
            _ => None,
        })
        .collect()
}

fn clean_round() -> [Logged; 3] {
    [
        Logged::BuildsPassed {
            commit: CommitId(0),
        },
        master(0),
        ended(0, true),
    ]
}

#[test]
fn a_check_runs_at_the_cost_of_its_recorded_runs_not_its_median() {
    // A median of 34,000 billion instructions is 2,000 CPU seconds; its four recorded runs
    // took 2 CPU seconds in all.
    let mut f = fixture(&[("unit:a", 34_000.0, false)]);
    f.snapshot_mut().check_days.push(CheckDay {
        day: "2026-11-30".to_owned(),
        check_name: "unit:a".to_owned(),
        stage: "tipbefore".to_owned(),
        runs: 4,
        failures: 0,
        cpu_s: 2.0,
    });
    let mut run = Run::new(f.build(), &Scenario::default());
    run.land(0, 1.0, false);
    run.run(1.0 + 1.0 / 60.0);
    assert_eq!(run.moves(), clean_round());
    let commands = tip_commands(&run);
    assert_eq!(commands.len(), 1);
    assert!((commands[0].0.cpu_s - 0.5).abs() < 1e-9, "{commands:?}");
}

#[test]
fn a_check_with_no_recorded_run_takes_its_familys_ratio() {
    // `unit:b`'s runs cost a hundredth of its median, so `unit:a`, with none, costs a hundredth
    // of its own: 20 CPU seconds of 2,000.
    let mut f = fixture(&[("unit:a", 34_000.0, false), ("unit:b", 1_700.0, false)]);
    f.snapshot_mut().check_days.push(CheckDay {
        day: "2026-11-30".to_owned(),
        check_name: "unit:b".to_owned(),
        stage: "tipbefore".to_owned(),
        runs: 2,
        failures: 0,
        cpu_s: 2.0,
    });
    let mut run = Run::new(f.build(), &Scenario::default());
    run.land(0, 1.0, false);
    run.run(1.5);
    assert_eq!(run.moves(), clean_round());
    let cost: f64 = tip_commands(&run).iter().map(|(spec, ..)| spec.cpu_s).sum();
    assert!((cost - 21.0).abs() < 1e-9, "{cost}");
}

#[test]
fn a_check_of_a_family_no_manifest_declares_holds_nothing() {
    // `gone` was removed from the manifests, but its check is still on in the hub's book, with
    // a defect that `T0` brings.
    let mut f = defect(
        fixture(&[("unit:a", 34.0, false), ("gone:a", 34.0, false)]),
        "gone:a",
        "T0",
    );
    unit_reads_core(&mut f);
    let mut run = Run::new(f.build(), &Scenario::default());
    run.land(0, 1.0, false);
    run.run(5.0);
    assert_eq!(run.moves(), clean_round());
    let families: Vec<Option<String>> = tip_commands(&run)
        .into_iter()
        .map(|(spec, ..)| spec.family)
        .collect();
    assert_eq!(families, [Some("unit".to_owned())]);
}

#[test]
fn a_bucket_of_fast_mode_asks_for_a_core_per_member() {
    // A bucket of four checks asks for four cores, as a batch of its members would; how many it
    // gets is the daemon's ledger's choice.
    let mut f = fixture(&[("unit:a", 340.0, false)]);
    f.snapshot_mut().members.insert("unit:a".to_owned(), 4);
    let mut run = Run::new(f.build(), &Scenario::default());
    run.land(0, 1.0, false);
    run.run(2.0);
    assert_eq!(run.moves(), clean_round());
    let commands = tip_commands(&run);
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].0.cores_asked, 4);
    assert!((commands[0].0.max_parallel - 4.0).abs() < 1e-9);
}

#[test]
fn portable_checks_run_on_the_platform_that_ran_the_most_at_the_tip() {
    // `m1` (linux) is the first tip machine, but `m2` (macos) ran a hundred times the checks.
    let mut f = fixture(&[("unit:a", 34.0, false)]).machine("m2", 8, 2);
    f.snapshot_mut().machines[1].os = "macos".to_owned();
    let mut round = f.snapshot_mut().tip_rounds[0].clone();
    f.snapshot_mut().tip_rounds[0].ran = 10;
    round.machine = "m2".to_owned();
    round.ran = 1000;
    f.snapshot_mut()
        .tip_rounds
        .push(TipRound { id: 2, ..round });
    let mut run = Run::new(f.build(), &Scenario::default());
    run.land(0, 1.0, false);
    run.run(2.0);
    let machines: Vec<MachineId> = tip_commands(&run)
        .into_iter()
        .map(|(spec, ..)| spec.machine)
        .collect();
    assert_eq!(machines, [MachineId(1)]);
    assert_eq!(run.state.master, Some(CommitId(0)));
}

#[test]
fn a_repair_closed_without_landing_ends_its_failure_at_the_tip() {
    let f = defect(fixture(&[("unit:a", 34.0, true)]), "unit:a", "T0");
    let mut scenario = Scenario::default();
    scenario.revert.stall_minutes = Limit::Off(Never::Off);
    let mut run = Run::new(f.build(), &scenario);
    run.land(0, 1.0, false);
    run.run(1.5);
    // The regression filed for `unit:a` is closed without a fix, as the agents part closes it.
    let filed = TicketId(3);
    run.state.close_regressions(|r| r.ticket == filed);
    run.state.closed.push(filed);
    run.land(1, 2.0, false);
    run.run(3.0);
    assert_eq!(
        run.moves(),
        [
            Logged::BuildsPassed {
                commit: CommitId(0)
            },
            regression("unit:a", Some(0), 3),
            ended(0, false),
            Logged::BuildsPassed {
                commit: CommitId(1)
            },
            master(1),
            ended(1, true),
        ]
    );
}
