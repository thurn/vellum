//! What outlives what in a container, with real processes whose checks wait on a file. The daemon
//! outlives the commands it serves, so the end of one never reaches another. A landing goes on
//! when its command is killed, as by the shell's time limit, and any other verb is stopped. When
//! the daemon itself is killed, the commands it served go on without it.

use std::process::{Child, Stdio};

use ignite_os::ipc::Ipc as _;
use ignite_os::occupants::Occupants as _;

use super::*;
use crate::fixture::until;

/// `slow` logs each check it runs, then waits until the test opens the gate.
const SLOW: &str = r#"[family.slow]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
list = '{adapter} list'
run = '{adapter} run {checks}'
inputs = ["src/b.txt"]
"#;

struct Waiting {
    id: TicketId,
    session: Container,
    gate: PathBuf,
    runs: PathBuf,
}

impl Waiting {
    /// A container that holds its ticket, with the `slow` family committed.
    fn new(cloud: &Cloud) -> Waiting {
        let (id, code) = cloud.reserved("Alpha waits for its host", SESSION);
        let session = cloud.container("box");
        let (status, text) = session.ignite(&[
            "start",
            id.as_str(),
            "--cloud-code",
            &code,
            "--cloud-hub",
            &cloud.listener(),
        ]);
        assert_eq!(status, Some(0), "{text}");
        // The host under test may be busy, and its other processes are no concern of the test.
        std::fs::write(session.home.join("no-outside-load"), "").unwrap();
        let (path, command, script) = crate::fixture::adapter("slow-checks");
        for (path, text) in [
            ("src/b.txt", "b\n".to_owned()),
            ("checks/families.toml", SLOW.replace("{adapter}", command)),
            (path, script),
        ] {
            let path = session.checkout.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        git(&session.checkout, &["add", "."]);
        git(
            &session.checkout,
            &["commit", "-q", "-m", "test: wait for a gate"],
        );
        Waiting {
            gate: cloud.root.join("gate"),
            runs: cloud.root.join("runs.log"),
            id,
            session,
        }
    }

    fn spawn(&self, name: &str, args: &[&str]) -> Child {
        let out = std::fs::File::create(self.output(name)).unwrap();
        crate::bin::ignite_bin()
            .args(args)
            .current_dir(&self.session.checkout)
            .env("IGNITE_HOME", &self.session.home)
            .env("IGNITE_CLOUD_DIR", &self.session.cloud_dir)
            .env(CONTAINER_MARKER, "1")
            .env("FIXTURE_GATE", &self.gate)
            .env("FIXTURE_RUNS", &self.runs)
            .stdin(Stdio::null())
            .stderr(out.try_clone().unwrap())
            .stdout(out)
            .spawn()
            .unwrap()
    }

    fn output(&self, name: &str) -> PathBuf {
        self.gate.with_file_name(format!("{name}.out"))
    }

    /// How many commands have started to run `check`.
    fn ran(&self, check: &str) -> usize {
        std::fs::read_to_string(&self.runs)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains(check))
            .count()
    }

    /// The process of the daemon that listens last, from the note it writes.
    fn daemon(&self) -> String {
        let notes = std::fs::read_to_string(self.session.home.join("cloud-daemon.log")).unwrap();
        let line = notes.lines().rfind(|line| line.ends_with(" listens"));
        line.unwrap().split(' ').nth_back(1).unwrap().to_owned()
    }

    /// Starts `args` beside a test of another command, calls `ends` with that one once both wait
    /// on their checks, and returns what `args` printed once it has passed.
    fn goes_on_after(&self, args: &[&str], ends: impl FnOnce(&mut Child)) -> String {
        let mut first = self.spawn("first", &["test", "slow:one"]);
        until(|| self.ran("slow:one") == 1);
        let mut served = self.spawn("served", args);
        until(|| self.ran("slow:two") == 1);
        ends(&mut first);
        std::fs::write(&self.gate, "").unwrap();
        let text = self.ended(&mut served, "served");
        first.wait().unwrap();
        text
    }

    /// What `child`, spawned as `name`, printed, once it has succeeded.
    fn ended(&self, child: &mut Child, name: &str) -> String {
        until(|| child.try_wait().unwrap().is_some());
        let text = std::fs::read_to_string(self.output(name)).unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(0), "{text}");
        text
    }

    /// Starts `ignite land`, and ends it once its first check waits, as the shell of a container
    /// ends a command after two hours: `SIGTERM` to the command and to every process below it.
    fn land_until_the_limit(&self) {
        let mut land = self.spawn("land", &["land", "-m", "The gate opens."]);
        until(|| self.ran("slow:one") == 1);
        let below = ignite_os::Native.live_descendants(land.id(), None).unwrap();
        for pid in std::iter::once(land.id()).chain(below) {
            signal("-TERM", &pid.to_string());
        }
        land.wait().unwrap();
    }

    fn landings(&self) -> Vec<ignite_store::local::rows::Handle> {
        let db = ignite_store::local::open(&self.session.home.join("daemon.db")).unwrap();
        let mut landings = ignite_store::local::handles::running(&db).unwrap();
        landings.extend(ignite_store::local::handles::ended(&db, "land", 9).unwrap());
        landings.retain(|row| row.verb == "land");
        landings
    }

    fn landed(&self) -> bool {
        self.landings().iter().all(|row| row.state == "done")
    }
}

fn signal(signal: &str, pid: &str) {
    let sent = Command::new("kill").args([signal, pid]).status().unwrap();
    assert!(sent.success(), "kill {signal} {pid}");
}

/// The landing keeps its process, and with it the passes it has lost and its place in the queue
/// for the lease. The next `ignite land` waits for it and starts no other.
#[test]
fn a_landing_outlives_its_command_and_the_next_one_joins_it() {
    let cloud = Cloud::new("land-limit");
    let waiting = Waiting::new(&cloud);
    waiting.land_until_the_limit();
    let before = waiting.landings();
    assert_eq!(before.len(), 1, "{before:?}");
    assert_eq!(before[0].state, "running", "{before:?}");
    assert!(before[0].pid.is_some(), "{before:?}");

    // A turn that ended now would let the container freeze around the landing.
    let parent = std::process::id().to_string();
    let end_turn = ["turn-ended", "--session", SESSION, "--parent", &parent];
    let (_, text) = waiting.session.ignite(&end_turn);
    assert!(text.starts_with("block"), "{text}");
    assert!(text.contains("ignite land again"), "{text}");

    let mut again = waiting.spawn("again", &["land", "-m", "The gate opens."]);
    let said = || std::fs::read_to_string(waiting.output("again")).unwrap();
    until(|| said().contains("starts no second landing"));
    let (_, text) = waiting.session.ignite(&end_turn);
    assert!(text.starts_with("pass"), "a command waits for it: {text}");

    std::fs::write(&waiting.gate, "").unwrap();
    let text = waiting.ended(&mut again, "again");
    assert_eq!(waiting.ran("slow:one"), 1, "{text}");
    let after = waiting.landings();
    assert_eq!(after.len(), 1, "{after:?}");
    assert_eq!((&after[0].id, after[0].pid), (&before[0].id, before[0].pid));
    assert_eq!(cloud.ticket(&waiting.id)["status"], "closed", "{text}");
}

#[test]
fn the_next_command_prints_the_result_of_a_landing_that_ended_unseen() {
    let cloud = Cloud::new("land-unseen");
    let waiting = Waiting::new(&cloud);
    waiting.land_until_the_limit();
    std::fs::write(&waiting.gate, "").unwrap();
    until(|| waiting.landed());
    let (status, text) = waiting.session.ignite(&["land", "-m", "The gate opens."]);
    assert_eq!(status, Some(0), "{text}");
    assert!(text.contains("finished while no command waited"), "{text}");
    assert!(text.contains("landed"), "{text}");
    assert_eq!(waiting.landings().len(), 1, "{text}");
}

#[test]
fn a_test_is_stopped_with_its_command_and_ends_no_other() {
    let cloud = Cloud::new("host-test");
    let waiting = Waiting::new(&cloud);
    let text = waiting.goes_on_after(&["test", "slow:two"], |first| {
        first.kill().unwrap();
        let notes =
            || std::fs::read_to_string(waiting.session.home.join("cloud-daemon.log")).unwrap();
        until(|| notes().contains("the command that asked for it has ended"));
    });
    assert_eq!(waiting.ran("slow:two"), 1, "run once: {text}");
    // The daemon can still hold the listener after both commands exit. Wait until
    // a new daemon can bind it, because only a daemon start prints the notice.
    let socket = waiting.session.home.join("daemon.sock");
    until(
        || match ignite_os::Native.listen(socket.to_str().unwrap()) {
            Ok(_) => true,
            Err(error) => {
                assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse, "{error}");
                false
            }
        },
    );
    let (status, text) = waiting.session.ignite(&["why", "slow:two"]);
    assert_eq!(status, Some(0), "{text}");
    assert!(text.contains("cut off  `ignite test slow:one`"), "{text}");
}

#[test]
fn a_test_whose_daemon_is_killed_is_run_again_by_its_own_command() {
    let cloud = Cloud::new("daemon-test");
    let waiting = Waiting::new(&cloud);
    let text = waiting.goes_on_after(&["test", "slow:two"], |_| {
        signal("-KILL", &waiting.daemon());
    });
    // Both commands lost their daemon, and the one that starts the next daemon prints this.
    let first = std::fs::read_to_string(waiting.output("first")).unwrap();
    assert!(
        [&text, &first]
            .map(|t| t.contains("cut off  `ignite test slow:two`"))
            .contains(&true),
        "{text}\n{first}"
    );
}

#[test]
fn a_check_whose_daemon_is_killed_goes_on_in_its_own_process() {
    let cloud = Cloud::new("daemon-check");
    let waiting = Waiting::new(&cloud);
    let text = waiting.goes_on_after(&["check"], |_| signal("-KILL", &waiting.daemon()));
    assert_eq!(waiting.ran("slow:two"), 1, "run once: {text}");
    assert!(!text.contains("cut off  `ignite check`"), "{text}");
}
