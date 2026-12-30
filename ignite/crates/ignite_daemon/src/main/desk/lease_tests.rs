use super::*;
use crate::trees::tests::{Fixture, git};
use ignite_core::protocol::client::Request;

#[test]
fn a_saved_ticket_fetches_its_base_and_never_leaks_a_tree_on_failure() {
    let fixture = Fixture::new(1, 1);
    let ticket = TicketId::new("work.1").unwrap();
    let session = SessionId::new("local_worker").unwrap();
    let saved = fixture.trees.config().save_branch(&ticket);
    git(
        &fixture.repo,
        &["push", "origin", &format!("HEAD:refs/heads/{saved}")],
    );
    let desk = TreeDeskOver::new(fixture.trees.clone(), "main");
    let request = Request {
        verb: "start".to_owned(),
        args: vec![ticket.to_string()],
        cwd: fixture.repo.clone(),
        session: Some(session.clone()),
        wait_s: 0,
        pid: None,
    };
    let missing = Commit::new("1".repeat(40)).unwrap();
    assert!(
        desk.lease(
            &ticket,
            &session,
            &missing,
            crate::claim::BuildChoice::default(),
            &request
        )
        .is_err()
    );
    assert_eq!(fixture.trees.free_ticket_trees().unwrap(), 1);

    let origin = git(&fixture.repo, &["remote", "get-url", "origin"]);
    let parent = fixture.repo.parent().unwrap();
    git(parent, &["clone", origin.trim(), "publisher"]);
    let publisher = parent.join("publisher");
    git(
        &publisher,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "--allow-empty",
            "-m",
            "Dependency lands",
        ],
    );
    git(&publisher, &["push", "origin", "main"]);
    let base = Commit::new(git(&publisher, &["rev-parse", "HEAD"]).trim()).unwrap();
    assert!(!refs::is_ancestor(&fixture.repo, &fixture.tip(), &base).unwrap());

    let claim::Lease::Leased(lease) = desk
        .lease(
            &ticket,
            &session,
            &base,
            crate::claim::BuildChoice::default(),
            &request,
        )
        .unwrap()
    else {
        panic!("the failed start should have left the ticket tree available");
    };
    assert_eq!(lease.at, base);
    assert_eq!(refs::head(&lease.path).unwrap(), base);
    assert_eq!(lease.resumed.unwrap().commits, 0);
}

#[test]
fn a_resumed_tree_behind_the_tip_has_the_base_of_its_saved_commits() {
    let fixture = Fixture::new(1, 2);
    let ticket = TicketId::new("work.1").unwrap();
    let session = SessionId::new("local_worker").unwrap();
    let saved = fixture.trees.config().save_branch(&ticket);
    let identity = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let commit = |args: &[&str]| {
        git(&fixture.repo, &[&identity[..], args].concat());
        Commit::new(git(&fixture.repo, &["rev-parse", "HEAD"]).trim()).unwrap()
    };
    let fork = fixture.tip();
    let draft = commit(&["commit", "--allow-empty", "-m", "Draft"]);
    git(
        &fixture.repo,
        &["push", "origin", &format!("HEAD:refs/heads/{saved}")],
    );
    git(&fixture.repo, &["reset", "--hard", fork.as_str()]);
    let tip = commit(&["commit", "--allow-empty", "-m", "Lands meanwhile"]);
    git(&fixture.repo, &["push", "origin", "main"]);

    let desk = TreeDeskOver::new(fixture.trees.clone(), "main");
    let request = Request {
        verb: "start".to_owned(),
        args: vec![ticket.to_string()],
        cwd: fixture.repo.clone(),
        session: Some(session.clone()),
        wait_s: 0,
        pid: None,
    };
    let claim::Lease::Leased(lease) = desk
        .lease(
            &ticket,
            &session,
            &tip,
            crate::claim::BuildChoice::default(),
            &request,
        )
        .unwrap()
    else {
        panic!("a tree is free");
    };
    assert_eq!(refs::head(&lease.path).unwrap(), draft);
    assert_eq!(desk.base(&lease.tree, &lease.at).unwrap(), fork);
}
