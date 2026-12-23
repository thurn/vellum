//! The first `ignite` command in a container serves the session's daemon to the others. When it
//! is killed, as by its shell's time limit, the others finish their work without it. Real
//! processes: a host whose check waits on a file, a second command it serves, and `kill -9`.

use std::process::{Child, Stdio};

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

    /// Starts `args` while another command serves the daemon, kills that command once both
    /// wait on their checks, and returns what `args` printed once it has passed.
    fn outlives_its_host(&self, args: &[&str]) -> String {
        let mut host = self.spawn("host", &["test", "slow:one"]);
        until(|| self.ran("slow:one") == 1);
        let mut served = self.spawn("served", args);
        until(|| self.ran("slow:two") == 1);
        host.kill().unwrap();
        host.wait().unwrap();
        std::fs::write(&self.gate, "").unwrap();
        until(|| served.try_wait().unwrap().is_some());
        let text = std::fs::read_to_string(self.output("served")).unwrap();
        assert_eq!(served.wait().unwrap().code(), Some(0), "{text}");
        text
    }
}

#[test]
fn a_test_whose_host_is_killed_is_run_again_by_its_own_command() {
    let cloud = Cloud::new("host-test");
    let waiting = Waiting::new(&cloud);
    let text = waiting.outlives_its_host(&["test", "slow:two"]);
    // The host's own command is named too: nobody else will say that it died.
    assert!(text.contains("cut off  `ignite test slow:one`"), "{text}");
    assert!(text.contains("cut off  `ignite test slow:two`"), "{text}");
}

#[test]
fn a_check_whose_host_is_killed_goes_on_in_its_own_process() {
    let cloud = Cloud::new("host-check");
    let waiting = Waiting::new(&cloud);
    let text = waiting.outlives_its_host(&["check"]);
    assert_eq!(waiting.ran("slow:two"), 1, "run once: {text}");
    assert!(!text.contains("cut off  `ignite check`"), "{text}");
}
