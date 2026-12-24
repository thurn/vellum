//! A landing tree that no lease holds, with a process still working in it: the process is ended
//! when nothing owns it, and named in a replay's refusal when something does.
// A Windows process shows no working directory, so there only an executable inside the tree
// would put it there. The ownership rules are the same on every system.

use std::io::{BufRead as _, BufReader};
use std::process::Stdio;

use ignite_core::ids::Handle;
use ignite_os::Native;
use ignite_os::occupants::Occupants as _;
use ignite_store::local::handles as handle_store;

use super::*;
use crate::steps::{Kind as StepKind, Work};

/// Starts a shell outside this process's descendants, which runs `sleep` in `dir`. Returns the
/// PIDs of the shell and of `sleep`.
fn orphaned_shell(dir: &Path) -> (u32, u32) {
    let script = "(sh -c '(cd \"$0\" && exec sleep 1000) >/dev/null & echo $$ $!; wait' \"$0\" &)";
    let mut starter = Command::new("/bin/sh")
        .args(["-c", script])
        .arg(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(starter.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    // The shell is adopted by the system once the one that started it has exited.
    starter.wait().unwrap();
    let pids: Vec<u32> = line
        .split_whitespace()
        .map(|p| p.parse().unwrap())
        .collect();
    // The shell prints the PID before that process has become `sleep`.
    while Native.process(pids[1]).unwrap().command != "sleep 1000" {
        std::thread::yield_now();
    }
    (pids[0], pids[1])
}

fn works_in(dir: &Path, pid: u32) -> bool {
    Native
        .occupants(dir)
        .unwrap()
        .iter()
        .any(|occupant| occupant.pid == pid)
}

/// On December 23, 2026 a machine lost one of its two landing trees for three hours to two
/// processes that a killed test had left there, while a tip round held the other.
#[test]
fn a_leftover_process_is_ended_and_its_landing_tree_leased_to_the_waiting_replay() {
    let f = Fixture::with_landing(0, 2, 2);
    let tip = f.tip();
    let round = f.trees.lease_landing("tip round", &tip).unwrap().unwrap();
    let other = f.trees.lease_landing("other", &tip).unwrap().unwrap();
    f.trees.release_landing(&other.tree, Some(&tip)).unwrap();
    let (_, left) = orphaned_shell(&other.path);

    let replay = f
        .trees
        .lease_landing_for_replay("local:T1:replay", None, &tip, &[])
        .unwrap()
        .expect("the leftover process does not keep the tree");

    assert_eq!(replay.tree, other.tree);
    assert_ne!(replay.tree, round.tree);
    assert!(!works_in(&other.path, left));
}

#[test]
fn a_process_that_a_live_verb_owns_is_spared_and_named_in_the_refusal() {
    let f = Fixture::with_landing(0, 1, 2);
    let tip = f.tip();
    let path = f.repo.join(".worktrees/landing-1");
    let (verb, command) = orphaned_shell(&path);
    f.record_handle("L-7", "running");
    let set_state = |state: &str| {
        let locked = f.trees.lock();
        let mut row = handle_store::get(&locked.db, "L-7").unwrap().unwrap();
        row.pid = Some(verb.into());
        row.state = state.to_owned();
        handle_store::upsert(&locked.db, &row).unwrap();
    };
    set_state("running");
    let replay = Handle::new("L-10").unwrap();
    f.record_handle("L-10", "running");
    let lease = || {
        f.trees
            .lease_landing_for_replay("local:T1:replay", Some(&replay), &tip, &[])
            .unwrap()
    };

    assert!(lease().is_none());
    assert!(works_in(&path, command));
    let holders = f.trees.landing_holders().unwrap();
    assert_eq!(
        holders,
        [format!(
            "landing-1: blocked by `sleep 1000` (PID {command}, running for 0 h 0 min)"
        )]
    );

    // Once the verb has ended, its command is a leftover.
    set_state("incomplete");
    assert!(lease().is_some());
    assert!(!works_in(&path, command));
}

#[test]
fn a_process_is_spared_while_a_step_runs_in_its_tree() {
    let f = Fixture::with_landing(0, 1, 2);
    let path = f.repo.join(".worktrees/landing-1");
    let (_, command) = orphaned_shell(&path);
    let step = f.trees.inner.steps.begin(
        StepKind::Verb("run".to_owned()),
        Work {
            tree: Some(id("landing-1")),
            tree_path: Some(path.clone()),
            ..Work::default()
        },
    );

    assert!(f.trees.lease_landing("tip", &f.tip()).unwrap().is_none());
    assert!(works_in(&path, command));

    step.finish();
    assert!(f.trees.lease_landing("tip", &f.tip()).unwrap().is_some());
    assert!(!works_in(&path, command));
}
