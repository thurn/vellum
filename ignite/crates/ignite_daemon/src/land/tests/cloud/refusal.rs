//! Remote read refusals stop a cloud landing and leave a bundle another checkout can land.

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
    assert!(!reply.text.contains("refused"), "{}", reply.text);
}
