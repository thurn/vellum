use std::cell::RefCell;
use std::path::PathBuf;

use ignite_core::fakes::FakeClock;
use ignite_core::protocol::delegation::{
    DelegationFile, DelegationResult, DelegationState, encode,
};
use ignite_core::time::Timestamp;

use super::*;

/// A fleet that runs every queued run: each read takes `step` seconds of the clock, the run is
/// pending for `reads_pending` reads with a progress line, then finishes with `result`.
struct FakeFleet<'a> {
    clock: &'a FakeClock,
    step: f64,
    reads_pending: usize,
    result: (DelegationResult, Vec<Vec<u8>>),
    submitted: RefCell<Vec<DelegationRequest>>,
    reads: RefCell<usize>,
    beats: RefCell<usize>,
}

impl<'a> FakeFleet<'a> {
    fn new(clock: &'a FakeClock, reads_pending: usize) -> Self {
        let kept = b"fn card() {}\n".to_vec();
        let result = DelegationResult {
            exit: Some(0),
            stdout: "ran      make ingest in 3 h: exit 0".to_owned(),
            files: vec![DelegationFile {
                path: "cards/new.rs".to_owned(),
                printed: "cards/new.rs".to_owned(),
                bytes: kept.len() as u64,
            }],
            deleted: vec!["cards/gone.rs".to_owned()],
            machine: "jarvis".to_owned(),
            ..DelegationResult::default()
        };
        FakeFleet {
            clock,
            step: 20.0,
            reads_pending,
            result: (result, vec![kept]),
            submitted: RefCell::new(Vec::new()),
            reads: RefCell::new(0),
            beats: RefCell::new(0),
        }
    }
}

impl RunHub for FakeFleet<'_> {
    fn save_head(&self) -> std::result::Result<Commit, String> {
        Ok(Commit::new("c".repeat(40)).unwrap())
    }

    fn submit(&self, request: &DelegationRequest) -> Result<String> {
        self.submitted.borrow_mut().push(request.clone());
        Ok("d1-1".to_owned())
    }

    fn read(&self, id: &str) -> Result<Poll> {
        assert_eq!(id, "d1-1");
        self.clock.advance(self.step);
        let mut reads = self.reads.borrow_mut();
        *reads += 1;
        if *reads <= self.reads_pending {
            return Ok(Poll::Pending(DelegationPending {
                state: DelegationState::Running,
                machine: Some("jarvis".to_owned()),
                progress: Some(format!("batch {} of 9", (*reads).min(9))),
            }));
        }
        Ok(Poll::Done(encode(&self.result.0, &self.result.1)))
    }

    fn beat(&self) {
        *self.beats.borrow_mut() += 1;
    }
}

/// A committed checkout holding `cards/gone.rs`.
fn checkout(name: &str) -> PathBuf {
    let root = ignite_core::test_files::temp_dir().join(name);
    std::fs::create_dir_all(root.join("cards")).unwrap();
    let git = |args: &[&str]| git_in(&root, args);
    git(&["init", "--quiet", "-b", "staging"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.com"]);
    std::fs::write(root.join("cards/gone.rs"), "old").unwrap();
    git(&["add", "."]);
    git(&["commit", "--quiet", "-m", "base"]);
    root
}

fn args(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_owned).collect()
}

fn clock() -> FakeClock {
    FakeClock::new(Timestamp::parse("2026-12-19T00:00:00Z").unwrap())
}

#[test]
fn a_run_longer_than_the_container_holds_runs_on_the_fleet_and_its_files_come_back() {
    let (clock, root) = (clock(), checkout("fleet-run-delegates"));
    let fleet = FakeFleet::new(&clock, 30);
    let mut said = Vec::new();
    let reply = start(
        &fleet,
        &root,
        &args("--class batch --hang-limit 6h --keep cards -- make ingest"),
        &clock,
        &mut |line| said.push(line.to_owned()),
    )
    .expect("a 6-hour run goes to the fleet");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("make ingest in 3 h: exit 0"));
    assert_eq!(fleet.submitted.borrow().len(), 1);
    let request = fleet.submitted.borrow()[0].clone();
    assert_eq!(request.name, RUN_DELEGATE);
    assert_eq!(request.args, args("make ingest"));
    let run = request.run.unwrap();
    assert_eq!((run.class.as_str(), run.hang_limit_s), ("batch", 6 * 3600));
    assert_eq!(run.keep, ["cards"]);
    assert_eq!(
        std::fs::read_to_string(root.join("cards/new.rs")).unwrap(),
        "fn card() {}\n"
    );
    assert!(!root.join("cards/gone.rs").exists());
    assert!(reply.text.contains("saved 1 files and deleted 1"));
    assert!(
        said.iter()
            .any(|line| line.contains("on jarvis: batch 9 of 9"))
    );
    assert!(
        *fleet.beats.borrow() >= 1,
        "the session tells the hub it is alive"
    );
}

#[test]
fn a_run_under_the_container_limit_runs_here_as_before() {
    let (clock, root) = (clock(), checkout("fleet-run-local"));
    let fleet = FakeFleet::new(&clock, 0);
    for short in [
        "--class batch --hang-limit 90m -- make test",
        "--class batch --hang-limit 2h -- make test",
        "--class batch -- make test",
    ] {
        assert!(start(&fleet, &root, &args(short), &clock, &mut |_| {}).is_none());
        assert!(!goes_to_fleet(&args(short)));
    }
    assert!(fleet.submitted.borrow().is_empty());
    assert!(goes_to_fleet(&args("--hang-limit 7201 -- make test")));
}

#[test]
fn a_wait_stops_before_the_container_limit_and_names_the_handle() {
    let (clock, root) = (clock(), checkout("fleet-run-wait-again"));
    let mut fleet = FakeFleet::new(&clock, (SESSION_WAIT_S / 20) as usize);
    fleet.result.0.exit = Some(2);
    fleet.result.0.stdout = "failed   count: exit 17".to_owned();
    fleet.result.0.stderr = "count exceeded".to_owned();
    let reply = start(
        &fleet,
        &root,
        &args("--class batch --hang-limit 8h --keep cards -- make count"),
        &clock,
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(reply.exit, Exit::Running);
    assert!(
        reply.text.contains("ignite wait fleet-d1-1"),
        "{}",
        reply.text
    );
    let waited = *fleet.reads.borrow() as f64 * fleet.step;
    assert!(waited < CONTAINER_COMMAND_LIMIT_S as f64 && waited >= SESSION_WAIT_S as f64);
    assert!(root.join("cards/gone.rs").exists());
    assert!(!root.join("cards/new.rs").exists());

    let reply = wait(&fleet, &root, "fleet-d1-1", &clock, &mut |_| {});
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("count: exit 17\ncount exceeded"));
    assert_eq!(fleet.submitted.borrow().len(), 1);
    assert_eq!(
        std::fs::read(root.join("cards/new.rs")).unwrap(),
        b"fn card() {}\n"
    );
    assert!(!root.join("cards/gone.rs").exists());
}

#[test]
fn a_local_pending_reply_from_an_older_fleet_runner_ends_with_a_clear_failure() {
    let (clock, root) = (clock(), checkout("fleet-run-local-handle"));
    let mut fleet = FakeFleet::new(&clock, 0);
    fleet.result.0.exit = Some(5);
    fleet.result.0.stdout = "next     ignite wait R-12".to_owned();
    let reply = start(
        &fleet,
        &root,
        &args("--hang-limit 6h --keep cards -- make count"),
        &clock,
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply
            .text
            .contains("jarvis stopped waiting before the run finished")
    );
    assert!(!reply.text.contains("R-12"));
    assert_eq!(fleet.submitted.borrow().len(), 1);
    assert!(root.join("cards/gone.rs").exists());
    assert!(!root.join("cards/new.rs").exists());
}

#[test]
fn uncommitted_work_is_refused_because_the_fleet_sees_only_commits() {
    let (clock, root) = (clock(), checkout("fleet-run-uncommitted"));
    std::fs::write(root.join("cards/edit.rs"), "new").unwrap();
    let fleet = FakeFleet::new(&clock, 0);
    let reply = start(
        &fleet,
        &root,
        &args("--hang-limit 6h -- make ingest"),
        &clock,
        &mut |_| {},
    )
    .unwrap();
    assert_eq!(reply.exit, Exit::Usage);
    assert!(reply.text.contains("cards/edit.rs"), "{}", reply.text);
    assert!(fleet.submitted.borrow().is_empty());
}

fn git_in(root: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}
