//! A test or run may be the last command a cloud worker gets to start.

use std::fs;
use std::sync::Arc;

use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::cloud::BundleStored;
use ignite_core::protocol::tickets::Status;
use ignite_git::refs;

use super::{Container, Context, Fixture, Verb, git};
use crate::claim::fakes::{FakeDesk, ticket};
use crate::cloud::tests::cloud_hub_for;
use crate::cloud_save::{CloudSaver, SavingVerb};
use crate::hubclient::tests::FakeHttpHub;

struct Command<F> {
    name: &'static str,
    during: F,
}

impl<F: Fn() + Send + Sync> Verb for Command<F> {
    fn name(&self) -> &'static str {
        self.name
    }

    fn run(&self, _: &Context, _: &Request) -> Reply {
        (self.during)();
        Reply::text(Exit::Success, "ran")
    }
}

fn command(
    worker: &Container,
    hub: &FakeHttpHub,
    name: &'static str,
    during: impl Fn() + Send + Sync + 'static,
) {
    // Recreate the saver for every command, as a new daemon or gate process would.
    let saver = Arc::new(CloudSaver {
        trees: worker.f.trees.clone(),
        hub: Arc::new(cloud_hub_for(hub.port, "T.1".parse().unwrap())),
        staging: "main".to_owned(),
        scratch: worker.records.join("bundles"),
    });
    let verb = SavingVerb::wrap(Box::new(Command { name, during }), &saver);
    let mut ctx = worker.ctx.clone();
    ctx.tree = Some(worker.lease.tree.clone());
    ctx.session = worker.f.trees.holder(&worker.lease.tree).unwrap();
    let req = Request {
        verb: name.to_owned(),
        args: vec!["unit".to_owned()],
        cwd: worker.lease.path.clone(),
        session: ctx.session.clone(),
        wait_s: 1,
        pid: None,
    };
    let reply = if name == "run" {
        verb.run_streaming(&ctx, &req, None)
    } else {
        verb.run(&ctx, &req)
    };
    assert_eq!(reply.text, "ran");
}

fn claim(held: bool) -> String {
    let desk = FakeDesk::default();
    let mut task = ticket("T.1", "recover edits", "");
    task.status = Status::InProgress;
    task.assignee = Some(if held {
        cloud_hub_for(1, task.id.clone())
            .session()
            .unwrap()
            .to_string()
    } else {
        "next-worker".to_owned()
    });
    desk.add(task);
    let tickets = desk.details.lock().unwrap();
    serde_json::to_string(tickets.values().next().unwrap()).unwrap()
}

fn uploads(hub: &FakeHttpHub) -> usize {
    hub.seen().iter().filter(|req| req.method == "PUT").count()
}

#[test]
fn a_test_loses_its_checkout_but_the_next_worker_resumes_the_edits() {
    let worker = Container::new(Fixture::checkout_only(1), vec![]);
    let repo = &worker.lease.path;
    let head = refs::head(repo).unwrap();
    let branch = worker.f.trees.config().save_branch(&"T.1".parse().unwrap());
    let next = Fixture::checkout_only(1);
    let remote = git(repo, &["remote", "get-url", "origin"]);
    git(&next.repo, &["remote", "set-url", "origin", remote.trim()]);
    let staging = refs::remote_tip(&next.repo, "origin", "main").unwrap();
    let checkout = next.repo.clone();
    let saved = branch.clone();
    let hub = FakeHttpHub::start_bytes(move |method, url, body| {
        if method == "GET" {
            assert_eq!(url, "/cloud/v1/tickets/T.1");
            return (200, claim(true));
        }
        assert_eq!((method, url), ("PUT", "/cloud/v1/bundle"));
        let file = checkout.join(".git/saved.bundle");
        fs::write(&file, body).unwrap();
        ignite_git::bundle::push(&checkout, &file, "origin", &saved).unwrap();
        let reply = BundleStored {
            saved: saved.clone(),
            bytes: body.len() as u64,
        };
        (200, serde_json::to_string(&reply).unwrap())
    });

    fs::create_dir_all(repo.join("out")).unwrap();
    fs::write(repo.join("out/generated"), "build").unwrap();
    command(&worker, &hub, "test", || {});
    assert_eq!(uploads(&hub), 0);
    fs::write(repo.join("a.txt"), "staged").unwrap();
    git(repo, &["add", "a.txt"]);
    fs::write(repo.join("a.txt"), "latest").unwrap();
    fs::write(repo.join("new.rs"), "new source").unwrap();
    let index = fs::read(repo.join(".git/index")).unwrap();
    let lost = repo.clone();
    command(&worker, &hub, "test", move || {
        assert_eq!(refs::head(&lost).unwrap(), head);
        assert_eq!(fs::read(lost.join(".git/index")).unwrap(), index);
        assert_eq!(fs::read_to_string(lost.join("a.txt")).unwrap(), "latest");
        assert_eq!(
            fs::read_to_string(lost.join("new.rs")).unwrap(),
            "new source"
        );
        assert_eq!(
            fs::read_to_string(lost.join("out/generated")).unwrap(),
            "build"
        );
        fs::remove_dir_all(&lost).unwrap();
    });
    assert_eq!(uploads(&hub), 1);
    let recovered = refs::remote_tip(&next.repo, "origin", &branch).unwrap();
    let lease = next.lease_at("T.1", staging, recovered);
    assert_eq!(
        fs::read_to_string(lease.path.join("a.txt")).unwrap(),
        "latest"
    );
    assert_eq!(
        fs::read_to_string(lease.path.join("new.rs")).unwrap(),
        "new source"
    );
    assert!(!lease.path.join("out/generated").exists());
    assert!(git(&lease.path, &["log", "-1", "--format=%B"]).contains(crate::trees::SAVED_TRAILER));
}

#[test]
fn unchanged_edits_and_a_later_check_do_not_replace_a_saved_run() {
    let (worker, _) = super::with_an_edit();
    let hub = FakeHttpHub::start_bytes(|method, _, body| {
        if method == "GET" {
            return (200, claim(true));
        }
        let reply = BundleStored {
            saved: "ignite/T.1".to_owned(),
            bytes: body.len() as u64,
        };
        (200, serde_json::to_string(&reply).unwrap())
    });
    let path = worker.lease.path.join("a.txt");
    fs::write(&path, "first").unwrap();
    command(&worker, &hub, "run", || {});
    assert_eq!(uploads(&hub), 1);
    command(&worker, &hub, "test", || {});
    command(&worker, &hub, "check", || {});
    assert_eq!(uploads(&hub), 1);
    fs::write(&path, "other").unwrap();
    command(&worker, &hub, "run", || {});
    assert_eq!(uploads(&hub), 2);
    command(&worker, &hub, "land", || {});
    assert_eq!(uploads(&hub), 2);
}

#[test]
fn a_lost_claim_cannot_overwrite_the_next_workers_bundle() {
    let worker = Container::new(Fixture::checkout_only(1), vec![]);
    fs::write(worker.lease.path.join("new.rs"), "new source").unwrap();
    let hub = FakeHttpHub::start(|_, _, _| (200, claim(false)));
    command(&worker, &hub, "run", || {});
    assert_eq!(hub.seen().len(), 1);
    assert_eq!(uploads(&hub), 0);
}

#[test]
fn a_commit_made_while_confirming_the_claim_supersedes_the_snapshot() {
    let worker = Container::new(Fixture::checkout_only(1), vec![]);
    let repo = worker.lease.path.clone();
    fs::write(repo.join("a.txt"), "old edit").unwrap();
    let hub = FakeHttpHub::start(move |method, _, _| {
        assert_eq!(method, "GET");
        Fixture::edit(&repo, &[("a.txt", "newer work")], "new commit");
        (200, claim(true))
    });
    command(&worker, &hub, "test", || {});
    assert_eq!(hub.seen().len(), 1);
    assert_eq!(uploads(&hub), 0);
}

#[test]
fn the_quota_stops_the_upload_without_stopping_the_command() {
    let worker = Container::new(Fixture::checkout_only(1), vec![]);
    fs::write(worker.lease.path.join("new.rs"), "new source").unwrap();
    let hub = FakeHttpHub::start_bytes(|method, _, _| {
        if method == "GET" {
            return (200, claim(true));
        }
        (
            507,
            r#"{"error":"the session has sent all the saved work it may"}"#.to_owned(),
        )
    });
    command(&worker, &hub, "test", || {});
    assert_eq!(uploads(&hub), 1);
}
