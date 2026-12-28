//! A daemon that restarts into a build whose landing code differs ends and repeats no landing's
//! work, whatever the landing is doing: the landing lands under its own build, and every check
//! command it needs runs once. A landing whose verb process dies goes on from the gate it passed.
//!
//! Both builds are the executable under test, stored in the Ignite home under the names of two
//! commits, as releases are. The second commit changes a file of the landing code, so a daemon
//! that compared the two builds would find them different. It is on the `release` branch only, and
//! only once the first daemon has stopped, so neither daemon has a release to build.

use ignite_core::protocol::hub::RegressionReport;
use ignite_core::protocol::tickets::{LeaseOp, LeaseReply};
use ignite_core::time::Timestamp;
use ignite_store::hub::{leases, tips};

use super::*;

/// `src/b.txt` with room for two changes that do not conflict: one to its first line and one to
/// its last.
const B: &str = "b\n1\n2\n3\n4\n5\nend\n";

/// Who holds the lease on `staging` when a test does.
const OTHER: &str = "other-machine:T.9";

/// Two builds of Ignite and the landing of one ticket.
struct Landings {
    drill: Drill,
    old: String,
    new: String,
    /// The ticket's tree and ID.
    tree: PathBuf,
    ticket: String,
}

impl Landings {
    /// A daemon of the first build, and a ticket tree whose change is `first` in place of the
    /// first line of `src/b.txt`. `more` is added to `ignite.toml`.
    fn new(name: &str, more: &str, first: &str) -> Landings {
        let more = format!("release = \"release\"\n\n{more}");
        let mut drill = Drill::with(name, &more, B);
        let seed = drill.root.join("seed");
        git(&seed, &["push", "-q", "origin", "staging:release"]);
        let old = head(&seed);
        git(&seed, &["switch", "-q", "-c", "release"]);
        let landing_code = "ignite/crates/ignite_daemon/src/land/lease.rs";
        commit_file(&seed, landing_code, "// fixed\n");
        let new = head(&seed);
        git(&seed, &["switch", "-q", "staging"]);
        let previous = stored(&drill, &old);
        let replacement = stored(&drill, &new);
        fs::create_dir_all(previous.parent().unwrap()).unwrap();
        fs::create_dir_all(replacement.parent().unwrap()).unwrap();
        fs::copy(crate::bin::ignite_path(), &previous).unwrap();
        // Copy the second executable within the same volume so APFS can clone its blocks.
        fs::copy(&previous, &replacement).unwrap();
        drill.executable = previous;
        drill.start_daemon();
        let session = Some("local_land");
        let (code, out) = drill.run(&drill.repo, session, &["--json", "start", "A landing"]);
        assert_eq!(code, Some(0), "{out}");
        let started: serde_json::Value = serde_json::from_str(&out).unwrap();
        let landings = Landings {
            tree: PathBuf::from(started["path"].as_str().unwrap()),
            ticket: started["ticket"]["id"].as_str().expect(&out).to_owned(),
            drill,
            old,
            new,
        };
        landings.edit(first);
        landings
    }

    /// Commits `first` as the first line of `src/b.txt` in the ticket's tree.
    fn edit(&self, first: &str) {
        commit_file(&self.tree, "src/b.txt", &B.replacen('b', first, 1));
    }

    fn land(&self) -> Child {
        self.drill
            .ignite(&self.tree, Some("local_land"), &["land", "-m", "Lands."])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    }

    /// The checks that landings ran, one line for each time a command ran one.
    fn ran(&self) -> Vec<String> {
        let mut runs = self.drill.runs();
        runs.retain(|run| run.starts_with("land "));
        runs
    }

    /// Lets the checks of the texts `sources` finish, or every check for none, in one step, so
    /// that no check reads a half-written file.
    fn open_gate(&self, sources: &[&str]) {
        let next = self.drill.root.join("gate-next");
        fs::write(&next, sources.join("\n")).unwrap();
        fs::rename(&next, &self.drill.gate).unwrap();
    }

    fn hub(&self) -> hub_database::Hub {
        hub_database::Hub(self.drill.root.join("hub.db"))
    }

    /// Stops the daemon and starts the second build, and waits until it has found the landing.
    fn restart_into_the_new_build(&mut self) {
        let mut daemon = self.drill.daemon.take().unwrap();
        stop(daemon.id());
        until("the first daemon ends", || {
            daemon.try_wait().unwrap().is_some()
        });
        let seed = self.drill.root.join("seed");
        git(&seed, &["push", "-q", "origin", "release"]);
        let before = self.drill.log();
        let log = fs::File::create(self.drill.root.join("daemon.log")).unwrap();
        self.drill.executable = stored(&self.drill, &self.new);
        let daemon = self
            .drill
            .ignite(&self.drill.repo, None, &["daemon"])
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap();
        self.drill.daemon = Some(daemon);
        until("the new daemon finds the landing", || {
            let exited = self.drill.daemon.as_mut().unwrap().try_wait().unwrap();
            assert_eq!(exited, None, "{before}\n{}", self.drill.log());
            self.drill.log().lines().any(|line| {
                line.contains("`ignite land`") && line.contains("still runs in its verb process")
            })
        });
    }

    /// Waits for `land` to land, and checks that it did so under the first build, in one run,
    /// with `ran` as the checks that ran since the log was last cleared, each once.
    fn lands_once(&self, land: Child, ran: usize) {
        let (code, out) = finish("`ignite land` ends", land);
        assert_eq!(code, Some(0), "{out}\n{}", self.drill.log());
        assert!(out.contains("landed"), "{out}");
        assert!(!out.contains("cut off"), "{out}");
        assert!(!out.contains("restarted under"), "{out}");
        self.ran_once(ran);
        let db = ignite_store::local::open_read_only(&self.drill.home.join("daemon.db")).unwrap();
        let landings = ignite_store::local::handles::ended(&db, "land", 9).unwrap();
        let landing = landings.iter().find(|row| row.state == "done").unwrap();
        assert_eq!(landing.executable.as_deref(), Some(self.old.as_str()));
        assert!(!self.drill.log().contains("again after the restart"));
    }

    fn ran_once(&self, ran: usize) {
        let mut runs = self.ran();
        runs.sort();
        assert_eq!(runs.len(), ran, "{runs:?}");
        runs.dedup();
        assert_eq!(runs.len(), ran, "a check ran twice: {runs:?}");
    }
}

/// The hub's database, which the test reads and changes beside the hub that serves it.
mod hub_database {
    use super::*;

    pub struct Hub(pub PathBuf);

    impl Hub {
        fn lease(&self, op: &LeaseOp) -> LeaseReply {
            let mut conn = ignite_store::hub::open(&self.0).unwrap();
            leases::apply(&mut conn, "staging", op, "other-machine", now()).unwrap()
        }

        /// Takes the lease on `staging`, so that no landing can push.
        pub fn take_lease(&self) {
            let taken = self.lease(&LeaseOp::Acquire {
                holder: OTHER.to_owned(),
                ttl_s: 3600,
                payload: None,
                no_queue: true,
                lost: None,
            });
            assert!(matches!(taken, LeaseReply::Held(_)), "{taken:?}");
        }

        pub fn free_lease(&self) {
            self.lease(&LeaseOp::Release {
                holder: OTHER.to_owned(),
                if_revision: None,
            });
        }

        /// Whether a landing waits for the lease.
        pub fn lease_wanted(&self) -> bool {
            let conn = ignite_store::hub::open(&self.0).unwrap();
            let leases = leases::list(&conn, now()).unwrap();
            leases.iter().any(|lease| !lease.waiters.is_empty())
        }

        /// Gives `ticket` an open regression of `check`, which is switched off.
        pub fn switch_off(&self, check: &str, ticket: &str, at: &str) {
            let conn = ignite_store::hub::open(&self.0).unwrap();
            let report = serde_json::json!({
                "check": check, "first_bad": at, "last_good": at, "caused_by": null, "output": "",
            });
            let report: RegressionReport = serde_json::from_value(report).unwrap();
            tips::regression(&conn, &report, ticket).unwrap();
            conn.execute(
                "INSERT INTO checks (name, family, kind, state, check_group)
                 VALUES (?1, 'slow', 'regression', 'off', '')
                 ON CONFLICT (name) DO UPDATE SET state = 'off'",
                [check],
            )
            .unwrap();
        }
    }

    fn now() -> Timestamp {
        use ignite_core::traits::Clock as _;
        ignite_core::time::SystemClock.now()
    }
}

fn stored(drill: &Drill, build: &str) -> PathBuf {
    let name = crate::bin::ignite_path().file_name().unwrap();
    drill.home.join("bin").join(build).join(name)
}

fn head(repo: &Path) -> String {
    text(&git(repo, &["rev-parse", "HEAD"])).trim().to_owned()
}

fn commit_file(repo: &Path, path: &str, text: &str) {
    let file = repo.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
    git(repo, &["add", path]);
    git(repo, &["commit", "-q", "-m", "feat: change a file"]);
}

/// Asks a daemon to stop, as the login service does.
#[cfg(unix)]
fn stop(pid: u32) {
    let mut kill = Command::new("kill");
    kill.args(["-TERM", &pid.to_string()]);
    assert!(kill.status().unwrap().success());
}

#[cfg(windows)]
fn stop(pid: u32) {
    kill(pid);
}

#[test]
fn a_landing_in_its_gate_lands_under_its_own_build() {
    let mut landings = Landings::new("gate", "", "mine");
    let land = landings.land();
    until("the gate runs", || landings.ran().len() == 2);
    landings.restart_into_the_new_build();
    landings.open_gate(&[]);
    landings.lands_once(land, 2);
}

/// The landing after a refused one runs the check that failed alone before its gate.
#[test]
fn a_landing_in_its_recheck_first_lands_under_its_own_build() {
    let mut landings = Landings::new("first", "", "BROKEN");
    let name = crate::bin::ignite_path().file_name().unwrap();
    assert!(
        !landings.drill.root.join(name).try_exists().unwrap(),
        "the two stored builds need no intermediate executable"
    );
    landings.open_gate(&[]);
    let (code, out) = finish("the first landing is refused", landings.land());
    assert_eq!(code, Some(2), "{out}\n{}", landings.drill.log());
    fs::remove_file(&landings.drill.gate).unwrap();
    fs::remove_file(&landings.drill.runs).unwrap();
    landings.edit("mine");
    let land = landings.land();
    until("the recheck runs", || landings.ran().len() == 1);
    assert!(landings.ran()[0].contains("slow:one"));
    landings.restart_into_the_new_build();
    landings.open_gate(&[]);
    landings.lands_once(land, 2);
}

/// Another commit changed the same file since the ticket's base, so the landing by verdict runs
/// `recheck_on_overlap` on the replayed commit once its gate has passed.
#[test]
fn a_landing_in_the_recheck_of_its_replay_lands_under_its_own_build() {
    let verdict = "[land]\nmode = \"verdict\"\nrecheck_on_overlap = [\"slow:one\"]\n";
    let mut landings = Landings::new("replay", verdict, "mine");
    let seed = landings.drill.root.join("seed");
    commit_file(&seed, "src/b.txt", &B.replace("end", "moved"));
    git(
        &seed,
        &["push", "-q", "origin", "staging", "staging:master"],
    );
    let gated = B.replacen('b', "mine", 1).trim_end().replace('\n', "|");
    landings.open_gate(&[&gated]);
    let land = landings.land();
    until("the recheck of the replay runs", || {
        landings.ran().iter().any(|run| run.ends_with("moved"))
    });
    landings.restart_into_the_new_build();
    landings.open_gate(&[]);
    landings.lands_once(land, 3);
}

#[test]
fn a_landing_waiting_for_its_turn_to_push_lands_under_its_own_build() {
    let mut landings = Landings::new("turn", "", "mine");
    landings.open_gate(&[]);
    landings.hub().take_lease();
    let land = landings.land();
    until("the landing waits for the lease", || {
        landings.hub().lease_wanted()
    });
    landings.restart_into_the_new_build();
    landings.hub().free_lease();
    landings.lands_once(land, 2);
}

/// A stored verdict does not serve a ticket that holds a switched-off check, so a landing whose
/// verb process died after its gate used to run the whole gate again.
#[test]
fn a_landing_whose_process_dies_after_its_gate_lands_without_another() {
    let landings = Landings::new("dies", "", "mine");
    let hub = landings.hub();
    hub.switch_off("slow:one", &landings.ticket, &landings.old);
    landings.open_gate(&[]);
    hub.take_lease();
    let land = landings.land();
    until("the landing waits for the lease", || hub.lease_wanted());
    for pid in landings.drill.verb_processes() {
        kill(pid);
    }
    until("the landing runs again", || {
        landings.drill.log().contains("again after the restart")
    });
    hub.free_lease();
    let (code, out) = finish("`ignite land` ends", land);
    assert_eq!(code, Some(0), "{out}\n{}", landings.drill.log());
    assert!(out.contains("resumed  from the gate"), "{out}");
    assert!(out.contains("in earlier runs that were cut off"), "{out}");
    landings.ran_once(2);
}
