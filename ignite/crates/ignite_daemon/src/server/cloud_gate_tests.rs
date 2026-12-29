use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;
use std::sync::mpsc::{self, Sender};

use ignite_core::protocol::cloud::{CloudGateExit, CloudGateFailure};
use ignite_core::protocol::host::{BuildWho, PROTOCOL_VERSION};
use ignite_os::ipc::Ipc as _;

use super::*;
use crate::cloud_progress::GateFailureSink;
use crate::server::wire::cloud::CloudListener;
use crate::server::{exchange_cloud, serve_cloud};
use crate::verbproc::SocketHost;

#[derive(Default)]
struct GateReports(Mutex<Vec<CloudGateFailure>>);

impl GateFailureSink for GateReports {
    fn failure(&self, report: &CloudGateFailure) -> Result<()> {
        lock(&self.0).push(report.clone());
        Ok(())
    }
}

// A temporary executable could still be starting when the client got its handle.
// Give the real daemon watcher a child that has already exited without a reply.
struct ExitedGate {
    home: PathBuf,
    status: ExitStatus,
}

impl VerbStarter for ExitedGate {
    fn start(&self, handle: &Handle) -> io::Result<Box<dyn VerbChild>> {
        let folder = crate::verbproc::folder(&self.home, handle);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("gate-stage"), "running the last gate stage")?;
        fs::write(folder.join("gate-error"), "igcw_0123abcd")?;
        Ok(Box::new(ExitedChild(self.status)))
    }
}

struct ExitedChild(ExitStatus);

impl VerbChild for ExitedChild {
    fn exited(&mut self) -> bool {
        true
    }

    fn status(&self) -> Option<ExitStatus> {
        Some(self.0)
    }
}

#[test]
fn the_daemon_reports_a_cloud_gate_process_that_exits_without_a_reply() {
    // Unix wait statuses encode the exit code in the high byte and the signal in the low bits.
    for (raw, exit, verdict) in [
        (9, CloudGateExit::Signal(9), "interrupted"),
        (101 << 8, CloudGateExit::Code(101), "failed"),
        (0, CloudGateExit::Code(0), "interrupted"),
    ] {
        let machine = Machine::new("cloud-gate", false);
        let sink = Arc::new(GateReports::default());
        let server = machine.daemon_over(
            None,
            Arc::new(ExitedGate {
                home: machine.scratch.home.clone(),
                status: ExitStatus::from_raw(raw),
            }),
            Some(sink.clone()),
        );
        let reply = server.handle(&request("land", 10));
        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        let last = lock(&sink.0).pop().expect("reported before answering");
        assert_eq!(last.verb, "land");
        assert_eq!(last.exit, exit);
        assert_eq!(last.verdict(), verdict);
        assert_eq!(last.stage, "running the last gate stage");
        assert_eq!(last.error, "igcw_[redacted]");
        assert_eq!(machine.ran_in_daemon("land"), 0);
    }
}

struct WaitingGate {
    started: Sender<Handle>,
    home: PathBuf,
}

struct WaitingChild {
    _lock: crate::verbproc::VerbLock,
}

impl VerbChild for WaitingChild {
    fn exited(&mut self) -> bool {
        false
    }
}

impl VerbStarter for WaitingGate {
    fn start(&self, handle: &Handle) -> io::Result<Box<dyn VerbChild>> {
        let held = crate::verbproc::hold(&self.home, handle)?.expect("new gate lock");
        self.started.send(handle.clone()).unwrap();
        Ok(Box::new(WaitingChild { _lock: held }))
    }
}

struct OwnerCommand;

impl Verb for OwnerCommand {
    fn name(&self) -> &'static str {
        "owner-command"
    }

    fn run(&self, _ctx: &Context, _req: &Request) -> Reply {
        Reply::text(Exit::Success, "owner's verdict")
    }
}

#[test]
fn a_cloud_socket_owner_keeps_another_clients_gate_connected_in_either_reply_order() {
    let owner_request = request("owner-command", 10);
    let owner_verdict = Reply::text(Exit::Success, "owner's verdict");

    for owner_first in [true, false] {
        let machine = Machine::new(
            if owner_first {
                "own-first"
            } else {
                "gate-first"
            },
            false,
        );
        let (signal, started) = mpsc::channel();
        let server = machine.daemon_over(
            None,
            Arc::new(WaitingGate {
                started: signal,
                home: machine.scratch.home.clone(),
            }),
            Some(Arc::new(GateReports::default())),
        );
        server.register_late(Box::new(OwnerCommand));
        let socket = machine
            .scratch
            .home
            .join("d.sock")
            .to_str()
            .unwrap()
            .to_owned();
        let listener = ignite_os::Native.listen(&socket).unwrap();
        let serving = CloudListener::start(server.clone(), listener).unwrap();
        let client_socket = socket.clone();
        let client = std::thread::spawn(move || {
            exchange_cloud(&client_socket, &request("land", 10), None).unwrap()
        });
        let handle = started.recv_timeout(Duration::from_secs(10)).unwrap();
        let finish_owner = || {
            assert_eq!(
                exchange_cloud(&socket, &owner_request, None).unwrap(),
                owner_verdict
            );
            serving.owner_finished();
        };
        if owner_first {
            finish_owner();
        }

        let verdict = finish_gate(&machine, &socket, handle);
        assert_eq!(client.join().unwrap(), verdict);
        if !owner_first {
            finish_owner();
        }

        serving.wait_for_idle();
        let late = exchange_cloud(&socket, &owner_request, None).unwrap();
        assert_eq!(late.exit, Exit::Unreachable, "{}", late.text);
        assert!(
            late.text.contains("retry the same command"),
            "{}",
            late.text
        );
        serving.stop_when_idle(&socket);

        let listener = ignite_os::Native.listen(&socket).unwrap();
        let (ready, listens) = mpsc::channel();
        let address = socket.clone();
        let daemon = std::thread::spawn(move || {
            serve_cloud(server, &address, listener, || ready.send(()).unwrap())
        });
        listens.recv().unwrap();
        let retried = exchange_cloud(&socket, &owner_request, None).unwrap();
        assert_eq!(retried, owner_verdict);
        // The daemon ends once it has answered its last client.
        daemon.join().unwrap().unwrap();
    }
}

fn finish_gate(machine: &Machine, socket: &str, handle: Handle) -> Reply {
    let host = SocketHost {
        socket: socket.to_owned(),
        cwd: context().repo,
    };
    let hello = host
        .hello(&Hello {
            handle: handle.clone(),
            protocol: PROTOCOL_VERSION,
            executable: "87631b5".to_owned(),
            pid: std::process::id(),
        })
        .expect("the gate reaches host-hello after the owner reads its reply");
    assert!(hello.running);
    let build = Build {
        request_id: RequestId::new(handle.clone(), 1),
        handle: handle.clone(),
        first_asked_at: T0,
        tree: TreeId::new("gate-tree").unwrap(),
        product: "compiler".to_owned(),
        packages: Vec::new(),
        next_packages: vec![],
        next_program: None,
        test_targets: ignite_core::inputs::TestTargets::new(),
        count_crates: None,
        who: BuildWho {
            class: Class::Land,
            ticket: None,
            session: None,
            retry_failure: false,
            reserve: None,
            sweep_cores: None,
        },
    };
    loop {
        match host.build(&build).unwrap() {
            BuildReply::Waiting { .. } => {}
            BuildReply::Built { .. } => break,
            other => panic!("unexpected compiler reply: {other:?}"),
        }
    }
    let verdict = Reply::text(Exit::Success, "gate's verdict");
    assert!(
        crate::handles::finish_in_row(&lock(&machine.db), &handle, &verdict, false, T0).unwrap()
    );
    // The watcher can also deliver the saved reply and let the socket close first.
    let _ = host.finished(&Finished { handle });
    verdict
}

/// The `Stop` hook ends its `ignite` command after 50 seconds, so a check that another command
/// starts meanwhile must not run in the hook's process.
#[test]
fn a_command_that_serves_alone_admits_no_other_client() {
    let machine = Machine::new("alone", false);
    let server = machine.daemon_over(
        None,
        machine.threads.clone(),
        Some(Arc::new(GateReports::default())),
    );
    server.register_late(Box::new(OwnerCommand));
    let socket = machine.scratch.home.join("d.sock");
    let socket = socket.to_str().unwrap().to_owned();
    let listener = ignite_os::Native.listen(&socket).unwrap();
    // The other client connects before the owner's command has ended, or after.
    let client =
        std::thread::spawn(move || exchange_cloud(&socket, &request("land", 10), None).unwrap());
    let reply = crate::server::serve_alone(&server, listener, &request("owner-command", 10));
    assert_eq!(reply.text, "owner's verdict");
    let refused = client.join().unwrap();
    assert!(crate::server::is_not_admitted(&refused), "{refused:?}");
    assert_eq!(machine.ran_in_process("land"), 0);
}

/// A container restart kills the daemon and the processes of its verbs. The next daemon ends
/// what was running, and the session is told once which commands died. A command that runs no
/// checks is not named.
#[test]
fn a_restarted_container_names_the_check_test_and_land_it_cut_off() {
    let machine = Machine::new("cut-off", false);
    let handles = Handles::open(Arc::new(FakeClock::new(T0)), machine.db.clone()).unwrap();
    let cut = |verb: &str, args: &[&str]| {
        let request = Request {
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
            ..request(verb, 0)
        };
        handles.create_for(verb, None, None, Some(&request))
    };
    let check = cut("check", &[]);
    let test = cut("test", &["unit:*"]);
    let land = cut("land", &["-m", "Two words."]);
    cut("run", &["--", "make"]);
    drop(handles);

    let home = &machine.scratch.home;
    let server = machine.daemon_over(
        None,
        machine.threads.clone(),
        Some(Arc::new(GateReports::default())),
    );
    drop(server);
    let told = crate::cloud_interrupted::take(home);
    let named: Vec<&str> = told
        .iter()
        .filter_map(|line| line.split(" died").next())
        .collect();
    assert_eq!(
        named,
        [
            format!("cut off  `ignite check` ({check})"),
            format!("cut off  `ignite land -m Two words.` ({land})"),
            format!("cut off  `ignite test unit:*` ({test})"),
        ],
        "{told:?}"
    );
    assert!(crate::cloud_interrupted::take(home).is_empty(), "told once");
}
