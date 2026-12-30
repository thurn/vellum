//! A verb process lends its build outputs while the daemon queues its command for cores.

use std::cell::{Cell, RefCell};

use ignite_core::fakes::FakeHost;
use ignite_core::protocol::host::{Hello, PROTOCOL_VERSION, RequestIds, RunReply};
use ignite_core::traits::{Launcher as _, Yields};

use super::*;

/// Records what the launcher asks of the outputs.
#[derive(Default)]
struct Outputs {
    asked: RefCell<Vec<&'static str>>,
    /// Another command has them when the cores come.
    taken: Cell<bool>,
    /// They cannot be had back at all.
    lost: bool,
}

impl Yields for Outputs {
    fn give_up(&self) {
        self.asked.borrow_mut().push("give up");
    }
    fn take_back(&self) -> bool {
        self.asked.borrow_mut().push("take back");
        !self.taken.take()
    }
    fn wait_for_turn(&self) -> bool {
        self.asked.borrow_mut().push("wait");
        !self.lost
    }
}

/// Runs a command against a daemon that answers `replies` first. Returns its exit code and what
/// each `host-run` call said of the outputs.
fn run(name: &str, replies: Vec<RunReply>, outputs: &Outputs) -> (Option<i32>, Vec<String>) {
    let scratch = Scratch::new(name);
    let host = Arc::new(FakeHost::default());
    host.set_runs_folder(scratch.runs());
    host.script_runs(replies);
    let handle = Handle::new("L-1").unwrap();
    scratch.finish_run(&handle, 1, 0);
    let hello = Hello {
        handle: handle.clone(),
        protocol: PROTOCOL_VERSION,
        executable: "1a2b3c4".to_owned(),
        pid: 42,
    };
    let launcher = super::super::remote::RemoteLauncher(Arc::new(super::super::remote::Remote {
        link: Arc::new(super::super::link::Link::new(host.clone(), hello, timing())),
        ids: Arc::new(RequestIds::new(handle)),
        clock: Arc::new(FakeClock::new(T0)),
        notes: scratch.home.clone(),
    }));
    let result = launcher.run_until_yielding(&spec(&["cargo", "test"]), outputs, &|| false);
    let said = (host.calls().into_iter())
        .filter(|(verb, _)| verb == "host-run")
        .map(|(_, call)| call["outputs"].as_str().unwrap().to_owned())
        .collect();
    (result.exit, said)
}

fn lend() -> RunReply {
    RunReply::Lend {
        what: "8 cores".to_owned(),
    }
}

#[test]
fn a_command_that_starts_at_once_lends_nothing() {
    let outputs = Outputs::default();
    let ran = run("lend-none", Vec::new(), &outputs);
    assert_eq!(ran, (Some(0), vec!["held".to_owned()]));
    assert!(outputs.asked.borrow().is_empty());
}

#[test]
fn outputs_in_use_when_the_cores_come_are_waited_for_without_the_cores() {
    let outputs = Outputs::default();
    outputs.taken.set(true);
    let queued = RunReply::Waiting {
        what: "build outputs".to_owned(),
    };
    let replies = vec![lend(), RunReply::Granted, queued, lend(), RunReply::Granted];
    let (exit, said) = run("lend-busy", replies, &outputs);
    assert_eq!(exit, Some(0));
    assert_eq!(said, ["held", "lent", "busy", "held", "lent", "held"]);
    let first = ["give up", "take back", "wait"];
    let second = ["give up", "take back"];
    assert_eq!(*outputs.asked.borrow(), [&first[..], &second].concat());
}

#[test]
fn a_command_that_cannot_have_its_outputs_back_never_starts() {
    let outputs = Outputs {
        lost: true,
        ..Outputs::default()
    };
    outputs.taken.set(true);
    let (exit, said) = run("lend-lost", vec![lend(), RunReply::Granted], &outputs);
    assert_eq!(exit, None);
    assert_eq!(said.last().unwrap(), "busy");
}
