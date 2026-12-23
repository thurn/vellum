//! Nightly exploration batches sized by what their checks cost, and workers that go on with the
//! family's next checks until the allowance is used.

use super::super::{Exit, Fixture, request};
use super::{NothingToBuild, TreeFixture};
use crate::idle::AuditVerb;
use crate::server::Verb;
use ignite_core::explore::{Assignment, AuditReply, AuditRequest, Completion, Lane};
use ignite_core::fakes::FakeClock;
use ignite_core::ids::TicketId;
use ignite_core::manifest::Manifest;
use ignite_core::protocol::{Outcome, Usage};
use ignite_core::traits::{Clock as _, CommandSpec, Launcher, RunResult};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const ONE_COMMAND: &str = r#"
[family.seeds]
stage = "nightly"
kind = "exploration"
adapter = "jsonl"
platforms = "any"
resources = ["engine"]
cores = 4
list = "echo list"
next = "seeds next"
run = "seeds run {checks}"
inputs = ["src/**"]
"#;

const MANY_COMMANDS: &str = r#"
[family.seeds]
stage = "nightly"
kind = "exploration"
adapter = "jsonl"
platforms = "any"
list = "echo list"
next = "seeds next"
run = "seeds run {checks}"
inputs = ["src/**"]
"#;

/// The checks of one command, and those it finished.
type Command = (Vec<String>, usize);

/// A family whose every check takes `check_s` seconds of one core. `next` prints as many new
/// checks as it is asked for, or `batch`. A command is stopped at its time limit.
struct Costly {
    clock: Arc<FakeClock>,
    outputs: PathBuf,
    check_s: f64,
    batch: usize,
    /// Commands of the second batch get no further than this many checks.
    cut_at: Option<usize>,
    printed: Mutex<usize>,
    wanted: Mutex<Vec<Option<usize>>>,
    commands: Mutex<Vec<Command>>,
}

impl Launcher for Costly {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let env = |name: &str| {
            let found = spec.env.iter().find(|(k, _)| k == name);
            found.map(|(_, value)| value.clone())
        };
        std::fs::create_dir_all(&self.outputs).unwrap();
        if spec.args[1] != "run" {
            let wanted = env("IGNITE_NEXT_CHECKS").map(|n| n.parse().unwrap());
            self.wanted.lock().unwrap().push(wanted);
            let mut printed = self.printed.lock().unwrap();
            let first = *printed;
            *printed += wanted.unwrap_or(self.batch);
            let lines: Vec<_> = (first..*printed)
                .map(|i| format!(r#"{{"check":"seeds:s{i}"}}"#))
                .collect();
            let output = self.outputs.join(format!("next-{first}"));
            std::fs::write(&output, lines.join("\n")).unwrap();
            return RunResult {
                exit: Some(0),
                output,
                usage: Usage::default(),
                hung: false,
            };
        }
        let checks = &spec.args[2..];
        let mut commands = self.commands.lock().unwrap();
        let done = match self.cut_at {
            Some(most) if commands.len() == 1 => most,
            _ => checks.len(),
        };
        commands.push((checks.to_vec(), done));
        drop(commands);
        // A command cut short may have been inside the check of its last line.
        let shown = if done < checks.len() { done + 1 } else { done };
        let lines: Vec<_> = checks[..shown]
            .iter()
            .map(|check| format!(r#"{{"check":"{check}","outcome":"pass"}}"#))
            .collect();
        std::fs::write(env("IGNITE_RESULTS").unwrap(), lines.join("\n")).unwrap();
        let wall_s = shown as f64 * self.check_s / f64::from(spec.cores);
        self.clock.advance(wall_s);
        RunResult {
            exit: (done == checks.len()).then_some(0),
            output: PathBuf::from("run.log"),
            usage: Usage {
                wall_s,
                cpu_s: shown as f64 * self.check_s,
                ..Usage::default()
            },
            hung: done < checks.len(),
        }
    }
}

/// Runs `batches` nightly batches of 1,800 CPU seconds and returns what each reported.
fn run(
    manifest: &str,
    shared_cores: u32,
    batches: i64,
    costly: Costly,
) -> (Vec<Completion>, Arc<Costly>) {
    let mut f = Fixture::new();
    let trees = TreeFixture::with_landing(1, 0, 1);
    let lease = trees.lease("T.1", false);
    let mut idle = f.idle();
    let files = [(PathBuf::from("checks/seeds.toml"), manifest.to_owned())];
    idle.settings.manifest = Manifest::from_files(&files).unwrap().into();
    idle.settings.shared_cores = shared_cores;
    idle.nightly_checkout(Arc::new(crate::cloud_trees::CloudLandTrees::new(
        crate::land::env::MachineTrees {
            trees: trees.trees.clone(),
        },
    )));
    idle.rerun = Arc::new(NothingToBuild);
    let costly = Arc::new(Costly {
        clock: f.clock.clone(),
        outputs: idle.settings.outputs.clone(),
        ..costly
    });
    f.ctx.tree = Some(lease.tree.clone());
    f.ctx.launcher = costly.clone();
    f.ctx.machine = ignite_core::ids::MachineId::new("cloud-1").unwrap();
    let verb = AuditVerb {
        idle: Arc::new(idle),
    };
    for id in 1..=batches {
        f.hub.script_audit_work(AuditReply {
            assigned: Some(Assignment {
                id,
                commit: trees.tip(),
                lane: Lane::Differential,
                family: "seeds".to_owned(),
                omitted: None,
                ticket: Some(TicketId::new("T.1").unwrap()),
                max_cpu_s: Some(1800),
                expires: Some(f.clock.now().plus_seconds(9. * 3600.)),
                matrix: None,
            }),
            ..AuditReply::default()
        });
        f.hub.script_audit_work(AuditReply::default());
    }
    let reply = verb.run(&f.ctx, &request("audit", &["--nightly", "T.1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let finished = f.hub.audit_work_requests().into_iter();
    let finished = finished.filter_map(|request| match request {
        AuditRequest::Finish(done) => Some(done),
        _ => None,
    });
    (finished.collect(), costly)
}

fn costly(check_s: f64, batch: usize) -> Costly {
    Costly {
        clock: Arc::new(FakeClock::new(ignite_core::time::Timestamp::from_millis(0))),
        outputs: PathBuf::new(),
        check_s,
        batch,
        cut_at: None,
        printed: Mutex::default(),
        wanted: Mutex::default(),
        commands: Mutex::default(),
    }
}

#[test]
fn a_batch_is_sized_by_the_cpu_a_check_was_measured_to_use() {
    // 2 CPU seconds a check: a batch meant to use 70% of 1,800 seconds holds 630.
    let (finished, costly) = run(ONE_COMMAND, 4, 2, costly(2., 100));
    let sizes: Vec<_> = costly
        .commands
        .lock()
        .unwrap()
        .iter()
        .map(|(checks, _)| checks.len())
        .collect();
    assert_eq!(sizes, [100, 630]);
    assert_eq!(*costly.wanted.lock().unwrap(), [None, Some(630)]);
    let cpu_s: Vec<_> = finished.iter().map(|done| done.cpu_s).collect();
    assert_eq!(cpu_s, [200., 1260.]);
}

#[test]
fn a_batch_cut_off_at_its_time_limit_keeps_its_finished_checks() {
    let cut = Costly {
        cut_at: Some(400),
        ..costly(2., 100)
    };
    let (finished, costly) = run(ONE_COMMAND, 4, 3, cut);
    assert_eq!(finished[1].outcome, Some(Outcome::Pass));
    let commands = costly.commands.lock().unwrap();
    let [_, (second, done), (third, _)] = commands.as_slice() else {
        panic!("three batches run one command each: {commands:?}");
    };
    // The third batch starts with the checks the second did not finish, and no finished check
    // is played again.
    assert_eq!(*done, 400);
    let unfinished = &second[*done..];
    assert_eq!(&third[..unfinished.len()], unfinished);
    assert!(
        third.len() > unfinished.len(),
        "the batch was not filled up"
    );
    assert!(!third.iter().any(|check| second[..*done].contains(check)));
}

#[test]
fn a_batch_goes_on_with_the_next_checks_until_one_would_pass_the_limit() {
    // One worker has 1,800 seconds, and `next` prints one check of 400 at a time. The first
    // batch learns the cost. The second plays four, and does not ask for a fifth, which would
    // be stopped at the limit.
    let (finished, costly) = run(MANY_COMMANDS, 1, 2, costly(400., 1));
    let cpu_s: Vec<_> = finished.iter().map(|done| done.cpu_s).collect();
    assert_eq!(cpu_s, [400., 1600.]);
    assert!(
        finished
            .iter()
            .all(|done| done.outcome == Some(Outcome::Pass))
    );
    let commands = costly.commands.lock().unwrap();
    let played: Vec<_> = commands.iter().flat_map(|(checks, _)| checks).collect();
    let expected: Vec<_> = (0..5).map(|i| format!("seeds:s{i}")).collect();
    assert_eq!(played, expected.iter().collect::<Vec<_>>());
    assert_eq!(*costly.printed.lock().unwrap(), 5);
}
