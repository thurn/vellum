//! Remote read refusals stop a cloud landing and leave a bundle another checkout can land. An
//! answer that was lost is not a refusal: a read is sent again, and a push is looked for on the
//! integration branch and never sent twice.

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;

use ignite_core::config::LandMode;

use super::{Arc, Container, Exit, Fixture, LandVerb, MachineId, git, refs, with_an_edit};
use crate::cloud_save::{CloudSaver, SavingVerb};
use crate::hubclient::tests::FakeHttpHub;
use crate::trees::tests::refuse_remote;

#[test]
fn a_refused_first_read_saves_work_for_an_eligible_checkout() {
    refused_fetch_handoff(false);
}

#[test]
fn a_refused_read_after_a_passing_gate_saves_work_for_an_eligible_checkout() {
    refused_fetch_handoff(true);
}

fn refused_fetch_handoff(after_gate: bool) {
    let (mut container, head) = with_an_edit();
    container.ctx.machine = MachineId::new("cloud-refused").unwrap();
    let remote = git(&container.f.repo, &["remote", "get-url", "origin"]);
    let eligible = Fixture::checkout_only(1);
    git(
        &eligible.repo,
        &["remote", "set-url", "origin", remote.trim()],
    );
    let staging = refs::remote_tip(&eligible.repo, "origin", "main").unwrap();
    refs::remote_tip(&eligible.repo, "origin", "master").unwrap();

    let ticket = "T.1".parse().unwrap();
    let saved_branch = container.f.trees.config().save_branch(&ticket);
    let hub_checkout = eligible.repo.clone();
    let hub_branch = saved_branch.clone();
    let hub = FakeHttpHub::start_bytes(move |method, url, body| {
        assert_eq!((method, url), ("PUT", "/cloud/v1/bundle"));
        let file = hub_checkout.join(".git/saved.bundle");
        std::fs::write(&file, body).unwrap();
        ignite_git::bundle::push(&hub_checkout, &file, "origin", &hub_branch).unwrap();
        let reply = ignite_core::protocol::cloud::BundleStored {
            saved: hub_branch.clone(),
            bytes: body.len() as u64,
        };
        (200, serde_json::to_string(&reply).unwrap())
    });
    let saver = Arc::new(CloudSaver {
        trees: container.f.trees.clone(),
        hub: Arc::new(crate::cloud::tests::cloud_hub_for(hub.port, ticket)),
        staging: "main".to_owned(),
        scratch: container.records.join("bundles"),
    });
    let land = SavingVerb::wrap(
        Box::new(LandVerb {
            landing: container.landing.clone(),
        }),
        &saver,
    );
    let repo = container.f.repo.clone();
    let refuse = move || {
        refuse_remote(
            &repo,
            "Permission denied (publickey). private-remote.invalid",
        );
    };
    if after_gate {
        container
            .gate
            .hooks
            .lock()
            .unwrap()
            .push_back(Box::new(refuse));
    } else {
        refuse();
    }

    let reply = container.run_land(land.as_ref());

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert!(
        reply.text.contains("access to the remote was refused"),
        "{}",
        reply.text
    );
    let stage = if after_gate {
        "reading main after the checks, before the push"
    } else {
        "reading main before this pass ran any check"
    };
    assert!(reply.text.contains(stage), "{}", reply.text);
    assert!(reply.text.contains(head.as_str()), "{}", reply.text);
    assert!(reply.text.contains("ignite release -m"), "{}", reply.text);
    assert!(
        !reply.text.contains("private-remote.invalid"),
        "{}",
        reply.text
    );
    assert_eq!(
        container.gate.passes.lock().unwrap().len(),
        usize::from(after_gate)
    );
    assert!(container.hub.leases.lock().unwrap().is_empty());
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&head);
    assert_eq!(
        std::fs::read_to_string(container.f.repo.join(".git/refused-remote")).unwrap(),
        "attempt\n"
    );
    assert_eq!(hub.seen().len(), 1);
    assert_eq!(
        refs::remote_tip(&eligible.repo, "origin", "main").unwrap(),
        staging
    );

    let recovered_head = refs::remote_tip(&eligible.repo, "origin", &saved_branch).unwrap();
    assert_eq!(recovered_head, head);
    let lease = eligible.lease_at("T.1", staging, recovered_head);
    let eligible = Container::from_lease(eligible, lease, vec![("unit:a", vec!["a.txt"])]);
    let resumed = eligible.land();

    assert_eq!(resumed.exit, Exit::Success, "{}", resumed.text);
    assert_eq!(eligible.ctx.git.tip("main").unwrap(), head);
    assert_eq!(eligible.hub.hub.landings().len(), 1);
}

#[test]
fn a_network_failure_is_not_reported_as_refused_access() {
    let (container, _) = with_an_edit();
    refuse_remote(&container.f.repo, "Connection timed out");

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert!(reply.text.starts_with("offline"), "{}", reply.text);
    let stage = "reading main before this pass ran any check";
    assert_eq!(reply.json.as_ref().unwrap()["failed_at"], stage);
    assert!(!reply.text.contains("refused"), "{}", reply.text);
}

const REGRESSIONS: &str = "GET /cloud/v1/regressions/open";

/// A container whose landing reads its regression checks from the hub at `port`.
fn reading_from(port: u16) -> Container {
    let (container, _) = with_an_edit();
    let hub = crate::cloud::tests::cloud_hub_for(port, "T.1".parse().unwrap());
    *container.hub.gate_reader.lock().unwrap() = Some(hub);
    container
}

/// A hub that closes the first connection once it has read the request, as a connection that
/// drops before the answer does, and answers the next one. Returns the requests it read.
fn drops_its_first_answer() -> (u16, std::thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let served = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for answers in [false, true] {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let head: Vec<String> = (lines.map(Result::unwrap))
                .take_while(|line| !line.is_empty())
                .collect();
            requests.push(head[0].clone());
            if answers {
                let body = r#"{"regressions":[]}"#;
                let length = body.len();
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
                )
                .unwrap();
            }
        }
        requests
    });
    (port, served)
}

/// The request that ended two landings at 5:37 PM Pacific on December 29, 2026.
#[test]
fn a_dropped_answer_about_the_regression_checks_is_asked_for_again_and_the_landing_lands() {
    let (port, served) = drops_its_first_answer();
    let container = reading_from(port);

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let requests = served.join().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(requests.iter().all(|line| line.starts_with(REGRESSIONS)));
    assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
    assert_eq!(container.hub.hub.landings().len(), 1);
}

#[test]
fn a_hub_that_never_answers_ends_the_landing_with_the_stage_and_what_is_kept() {
    let hub = FakeHttpHub::start(|_, _, _| (502, "Bad Gateway".to_owned()));
    let container = reading_from(hub.port);
    let staging = container.ctx.git.tip("main").unwrap();

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    for part in [
        "at       reading the regression checks the ticket holds",
        "kept     nothing was pushed",
        "next     run `ignite land` again",
    ] {
        assert!(reply.text.contains(part), "{}", reply.text);
    }
    let stage = reply.json.unwrap()["failed_at"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(stage.contains(REGRESSIONS), "{stage}");
    assert!(stage.ends_with("answered 502: Bad Gateway"), "{stage}");
    assert!(container.gate.passes.lock().unwrap().is_empty());
    assert!(container.hub.hub.landings().is_empty());
    assert_eq!(container.ctx.git.tip("main").unwrap(), staging);
}

#[test]
fn a_hub_that_refuses_the_token_is_asked_once() {
    let hub = FakeHttpHub::start(|_, _, _| (401, r#"{"error":"revoked"}"#.to_owned()));
    let container = reading_from(hub.port);

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert_eq!(hub.seen().len(), 1);
    assert!(container.gate.passes.lock().unwrap().is_empty());
    assert!(container.hub.hub.landings().is_empty());
}

/// Gives the remote a `name` hook that notes each push in the file `pushes` and then runs `then`.
fn hook_remote(container: &Container, name: &str, then: &str) -> std::path::PathBuf {
    let remote = git(&container.f.repo, &["remote", "get-url", "origin"]);
    let remote = std::path::PathBuf::from(remote.trim());
    let hooks = remote.join("test-hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let pushes = remote.join("pushes");
    let script = format!("#!/bin/sh\necho push >> '{}'\n{then}\n", pushes.display());
    let hook = hooks.join(name);
    std::fs::write(&hook, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(
        &remote,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    pushes
}

/// The remote's `git receive-pack` moves the branch and is killed before it answers.
#[test]
fn a_push_whose_answer_is_lost_lands_in_the_same_command_without_a_second_push() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (mut container, head) = with_an_edit();
        container.ctx.config.land.mode = mode;
        // Advance main so both modes must land a new commit for the ticket's edit.
        let staging = container
            .f
            .land_other(&[("b.txt", "theirs\n")], "another landing");
        let pushes = hook_remote(&container, "post-receive", "kill -9 $PPID");

        let reply = container.land();

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(std::fs::read_to_string(pushes).unwrap(), "push\n");
        let git = &container.ctx.git;
        let tip = git.tip("main").unwrap();
        assert!(git.is_ancestor(&staging, &tip).unwrap());
        assert_eq!(git.changed(&staging, &tip).unwrap(), ["a.txt"]);
        assert_eq!(git.changed(&head, &tip).unwrap(), ["b.txt"]);
        assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
        let landed = container.hub.hub.landings();
        assert_eq!(landed.len(), 1);
        assert_eq!(landed[0].work.commits, [tip]);
        assert!(container.landing.records.all().unwrap().is_empty());
    }
}

#[test]
fn a_push_that_the_remote_refuses_is_sent_once_and_leaves_no_record() {
    let (container, _) = with_an_edit();
    let staging = container.ctx.git.tip("main").unwrap();
    let pushes = hook_remote(&container, "pre-receive", "exit 1");

    let reply = container.land();

    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert_eq!(std::fs::read_to_string(pushes).unwrap(), "push\n");
    assert_eq!(container.ctx.git.tip("main").unwrap(), staging);
    assert!(container.hub.hub.landings().is_empty());
    assert!(container.landing.records.all().unwrap().is_empty());
}
