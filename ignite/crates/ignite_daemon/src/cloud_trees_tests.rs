//! A cloud landing borrows the checkout as its landing tree and gives it back on its branch.

use std::fs;

use ignite_git::refs;

use super::*;
use crate::trees::tests::{Fixture, git};

/// A machine with one ticket tree leased on its branch at the tip, and no landing tree, as a
/// cloud container's checkout is.
fn container() -> (Fixture, crate::trees::TreeLease, CloudLandTrees) {
    let f = Fixture::with_landing(1, 0, 3);
    let lease = f.lease("T.1", false);
    let land = CloudLandTrees::new(MachineTrees {
        trees: f.trees.clone(),
    });
    (f, lease, land)
}

#[test]
fn a_clean_checkout_is_lent_at_the_commit_and_given_back_on_its_branch() {
    let (f, lease, land) = container();
    let older = refs::first_parents(&lease.path, &f.tip(), 2).unwrap()[1].clone();

    let lent = land.lease_landing("L:replay", &older).unwrap().unwrap();
    assert_eq!(lent.tree, lease.tree);
    assert_eq!(refs::head(&lease.path).unwrap(), older);
    assert_eq!(refs::branch(&lease.path).unwrap(), None);
    // Asked again while lent, the same checkout moves to the new commit.
    let again = land.lease_landing("L:base", &f.tip()).unwrap().unwrap();
    assert_eq!(again.tree, lease.tree);
    assert_eq!(refs::head(&lease.path).unwrap(), f.tip());

    land.release_landing(&lent.tree, Some(&f.tip())).unwrap();
    assert_eq!(
        refs::branch(&lease.path).unwrap().as_deref(),
        Some(lease.branch.as_str())
    );
    assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
    assert!(land.lent().is_none());
}

#[test]
fn a_checkout_with_edits_is_not_lent() {
    let (f, lease, land) = container();
    fs::write(lease.path.join("a.txt"), "an edit\n").unwrap();
    assert!(land.lease_landing("L:replay", &f.tip()).unwrap().is_none());
    assert_eq!(
        refs::branch(&lease.path).unwrap().as_deref(),
        Some(lease.branch.as_str())
    );
    assert_eq!(
        fs::read_to_string(lease.path.join("a.txt")).unwrap(),
        "an edit\n"
    );
}

#[test]
fn the_gate_asking_for_the_commit_the_checkout_holds_gates_in_the_ticket_tree() {
    let (f, lease, land) = container();
    assert!(land.lease_landing("L", &f.tip()).unwrap().is_none());
    assert_eq!(
        refs::branch(&lease.path).unwrap().as_deref(),
        Some(lease.branch.as_str())
    );
    assert!(land.lent().is_none());
}

#[test]
fn an_interrupted_verb_can_only_restore_its_own_borrowed_checkout() {
    use crate::host::LandingTrees;

    let (f, lease, land) = container();
    let older = refs::first_parents(&lease.path, &f.tip(), 2).unwrap()[1].clone();
    let owner = Handle::new("L-33").unwrap();
    let other = Handle::new("L-34").unwrap();

    assert!(land.lease("L:base", &owner, &older, 0).unwrap().is_some());
    assert!(land.lease("L:base", &other, &older, 0).unwrap().is_none());
    land.abandon(&other).unwrap();
    assert_eq!(refs::branch(&lease.path).unwrap(), None);

    land.abandon(&owner).unwrap();
    assert_eq!(refs::branch(&lease.path).unwrap(), Some(lease.branch));
    assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
}

#[test]
fn nightly_borrows_only_its_clean_checkout_and_verifies_the_pin_on_both_sides() {
    let (f, lease, land) = container();
    let older = refs::first_parents(&lease.path, &f.tip(), 2).unwrap()[1].clone();
    let ticket = TicketId::new("T.1").unwrap();
    let other = TicketId::new("T.2").unwrap();
    assert!(land.with_nightly(&lease.tree, &other, |_| Ok(())).is_err());
    for pin in [&older, &lease.at] {
        let actual = land
            .with_nightly(&lease.tree, &ticket, |checkout| {
                checkout.on_master(pin, true, |_, path| refs::head(path))
            })
            .unwrap();
        assert_eq!(actual, *pin);
        assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
        assert_eq!(
            refs::branch(&lease.path).unwrap(),
            Some(lease.branch.clone())
        );
    }
    fs::write(lease.path.join("a.txt"), "unsaved").unwrap();
    for pin in [&older, &lease.at] {
        assert!(
            land.with_nightly(&lease.tree, &ticket, |checkout| checkout.on_master(
                pin,
                true,
                |_, _| Ok(())
            ))
            .is_err()
        );
        assert_eq!(
            fs::read_to_string(lease.path.join("a.txt")).unwrap(),
            "unsaved"
        );
        assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
    }
    assert_eq!(
        land.ticket_tree(&lease.tree).unwrap().unwrap().ticket,
        ticket
    );
}

#[test]
fn matrix_pins_are_independent_and_an_exploration_error_returns_the_branch() {
    let (f, lease, land) = container();
    let commits = refs::first_parents(&lease.path, &f.tip(), 3).unwrap();
    let ticket = TicketId::new("T.1").unwrap();
    let result = land.with_nightly(&lease.tree, &ticket, |checkout| {
        checkout.on_master(&commits[1], true, |_, _| Ok(()))?;
        for pin in &commits[1..] {
            let actual = checkout.on_master(pin, false, |_, path| refs::head(path))?;
            assert_eq!(&actual, pin);
            assert_eq!(refs::branch(&lease.path)?.as_ref(), Some(&lease.branch));
        }
        checkout.on_master(&commits[2], true, |_, path| {
            assert_eq!(refs::head(path)?, commits[2]);
            Err::<(), _>(Error::Io("audit failed".into()))
        })
    });
    assert!(matches!(result, Err(Error::Io(reason)) if reason == "audit failed"));
    assert_eq!(refs::branch(&lease.path).unwrap(), Some(lease.branch));
    assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
    assert!(land.uncommitted(&lease.path).unwrap().is_empty());
}

#[test]
fn nightly_leaves_edits_at_the_pin_untouched() {
    let (f, lease, land) = container();
    let older = refs::first_parents(&lease.path, &f.tip(), 2).unwrap()[1].clone();
    let ticket = TicketId::new("T.1").unwrap();
    let result = land.with_nightly(&lease.tree, &ticket, |checkout| {
        let ran = checkout.on_master(&older, true, |_, path| {
            fs::write(path.join("a.txt"), "unsaved")?;
            Ok(())
        });
        assert!(ran.is_err());
        ran
    });
    assert!(result.is_err());
    assert_eq!(refs::head(&lease.path).unwrap(), older);
    assert_eq!(
        fs::read_to_string(lease.path.join("a.txt")).unwrap(),
        "unsaved"
    );
}

#[test]
fn nightly_checks_ownership_again_before_reusing_or_restoring_the_pin() {
    let (f, lease, land) = container();
    let older = refs::first_parents(&lease.path, &f.tip(), 2).unwrap()[1].clone();
    let ticket = TicketId::new("T.1").unwrap();
    let result = land.with_nightly(&lease.tree, &ticket, |checkout| {
        checkout.on_master(&older, true, |_, _| Ok(()))?;
        f.trees
            .set_ticket(&lease.tree, &TicketId::new("T.2").unwrap())?;
        checkout.on_master(&older, true, |_, _| panic!("the lease changed"))
    });
    assert!(matches!(result, Err::<(), _>(Error::Invalid(_))));
    assert_eq!(refs::head(&lease.path).unwrap(), older);
    assert_eq!(refs::branch(&lease.path).unwrap(), None);
}

#[test]
fn nightly_keeps_pin_across_continuations_and_switches_directly_between_pins() {
    let (f, lease, land) = container();
    let commits = refs::first_parents(&lease.path, &f.tip(), 3).unwrap();
    let ticket = TicketId::new("T.1").unwrap();
    let history = || git(&lease.path, &["reflog", "--format=%H", "HEAD"]);
    let before = history();

    // First invocation keeps the detached pin for the next continuation.
    land.with_nightly(&lease.tree, &ticket, |checkout| {
        checkout.on_master(&commits[1], true, |_, path| {
            assert_eq!(refs::head(path)?, commits[1]);
            Ok(())
        })?;
        checkout.keep_pin();
        Ok(())
    })
    .unwrap();
    assert_eq!(refs::head(&lease.path).unwrap(), commits[1]);
    assert_eq!(refs::branch(&lease.path).unwrap(), None);

    // Continuation at the same pin does not switch branches, and advancing to a
    // second pin switches directly without bouncing through the ticket branch.
    land.with_nightly(&lease.tree, &ticket, |checkout| {
        checkout.on_master(&commits[1], true, |_, path| {
            assert_eq!(refs::head(path)?, commits[1]);
            Ok(())
        })?;
        checkout.on_master(&commits[2], true, |_, path| {
            assert_eq!(refs::head(path)?, commits[2]);
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(refs::branch(&lease.path).unwrap(), Some(lease.branch));
    assert_eq!(refs::head(&lease.path).unwrap(), lease.at);
    let expected = format!("{}\n{}\n{}\n", lease.at, commits[2], commits[1]);
    assert_eq!(history(), format!("{expected}{before}"));
}

/// A retry can keep the restored outputs until the leased head changes. The mirror
/// holds only the tip, so it cannot supply a pack for the tip's parent.
#[test]
fn a_checkout_retry_only_keeps_the_pack_of_the_same_head() {
    let (fixture, url) = trees::behind_its_mirror();
    let tree = TreeId::new(trees::CHECKOUT_TREE).unwrap();
    let restore = || {
        fixture
            .trees
            .unpack_cloud_pack(&tree, &url, &["a.txt".to_owned()], 0, None)
            .unwrap()
    };
    assert!(matches!(restore(), trees::PackOutcome::Unpacked { .. }));
    assert!(
        matches!(restore(), trees::PackOutcome::Skipped(reason) if reason.contains("already restored"))
    );
    git(&fixture.repo, &["checkout", "--quiet", "--detach", "HEAD^"]);
    assert!(matches!(restore(), trees::PackOutcome::Skipped(reason) if reason.contains("no pack")));
}

/// A build that goes on without a nearer pack, because another command uses the tree, leaves the
/// look to the next build. A build that looked and found nothing to wait for does not look again.
#[test]
fn a_build_that_found_the_tree_in_use_leaves_the_look_to_the_next_build() {
    let (f, url) = trees::behind_its_mirror();
    let tree = TreeId::new(trees::CHECKOUT_TREE).unwrap();
    let repack = Repack {
        trees: f.trees.build_control(),
        url,
        paths: vec!["a.txt".to_owned()],
        packs: std::collections::BTreeMap::new(),
        looked: Mutex::new(HashMap::new()),
        looked_extra: Mutex::new(HashMap::new()),
        built: Mutex::new(HashMap::new()),
        passed: Mutex::new(HashMap::new()),
    };
    let run = trees::running(&f.trees, &f.repo, "R-1");
    repack.before_build(&tree, "out");
    assert!(repack.looked.lock().unwrap().is_empty());
    drop(run);
    repack.before_build(&tree, "out");
    assert_eq!(
        repack.looked.lock().unwrap().get(&tree),
        Some(&refs::head(&f.repo).unwrap())
    );
}

#[test]
fn a_protected_landings_commit_goes_to_the_hub_as_a_bundle_of_what_staging_lacks() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let seen = sent.clone();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        use std::io::{Read as _, Write as _};
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let read = stream.read(&mut buffer).unwrap();
            assert!(read > 0, "the request ended before its bundle");
            request.extend_from_slice(&buffer[..read]);
            let text = String::from_utf8_lossy(&request).to_lowercase();
            let length = text
                .split_once("content-length: ")
                .and_then(|(_, rest)| rest.split_once("\r\n")?.0.parse::<usize>().ok());
            let head = request.windows(4).position(|bytes| bytes == b"\r\n\r\n");
            if let (Some(length), Some(head)) = (length, head)
                && request.len() >= head + 4 + length
            {
                break;
            }
        }
        seen.lock().unwrap().extend(request);
        let body = r#"{"saved": "refs/ignite/protected/T.1", "bytes": 1}"#;
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
        stream.write_all((head + body).as_bytes()).unwrap();
    });
    let (f, lease, land) = container();
    let ticket = TicketId::new("T.1").unwrap();
    assert!(
        land.publish_protected(&lease.path, &ticket, &lease.at)
            .is_err()
    );

    let hub = Arc::new(crate::cloud::tests::cloud_hub(port));
    let scratch = f.repo.with_extension("bundles");
    let land = land.publishing(hub, "main", scratch.clone());
    // The rebased commit is in the object database only: no branch or `HEAD` names it.
    let tree = format!("{}^{{tree}}", lease.at);
    let at = lease.at.as_str();
    let args = ["commit-tree", &tree, "-p", at, "-m", "rebased"];
    let rebased: Commit = git(&lease.path, &args).trim().parse().unwrap();

    land.publish_protected(&lease.path, &ticket, &rebased)
        .unwrap();

    let request = String::from_utf8_lossy(&sent.lock().unwrap()).into_owned();
    assert!(
        request.starts_with("PUT /cloud/v1/protected-commit "),
        "{request}"
    );
    assert!(request.contains(&format!("\n{rebased} refs/")), "{request}");
    // The commit that `staging` holds is named as one the hub must have, and not sent.
    assert!(request.contains(&format!("\n-{at}")), "{request}");
    assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
}
