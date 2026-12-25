//! The commit of a cloud session's protected landing, which the hub's machine pushes and deletes
//! for it.

use ignite_core::protocol::hub::protected_ref;
use serde_json::json;

use super::support::*;

#[test]
fn the_hub_publishes_a_cloud_landings_protected_commit_until_the_landing_ends() {
    let hubs = Hubs::start("protected");
    let id = hubs.create("Cloud work", None);
    let tokens = hubs.session(&id);
    let work = Some(tokens.work.as_str());
    let remote = hubs.dir.join("remote.git");
    let protected = protected_ref(&id.parse().unwrap());

    // Another landing moved the branch after the hub's checkout last fetched it, and the
    // session's commit is on top.
    git(&hubs.dir, &["clone", "--quiet", "remote.git", "worker"]);
    let worker = hubs.dir.join("worker");
    let commit = ["commit", "--quiet", "--allow-empty", "-m"];
    git(&worker, &[&commit[..], &["landed"]].concat());
    git(&worker, &["push", "--quiet", "origin", "HEAD:staging"]);
    git(&worker, &[&commit[..], &["work"]].concat());
    let range = "origin/staging..HEAD";
    git(
        &worker,
        &["bundle", "create", "--quiet", "../p.bundle", range],
    );
    let bundle = std::fs::read(hubs.dir.join("p.bundle")).unwrap();

    let stored = hubs.cloud("PUT", "/protected-commit", work, &bundle);
    assert_eq!(stored.status, 200, "{}", stored.text());
    assert_eq!(stored.json()["saved"], protected.as_str());
    let head = git(&worker, &["rev-parse", "HEAD"]);
    assert_eq!(git(&remote, &["rev-parse", &protected]), head);

    // It is no saved work: a release must not offer it to the next worker.
    let refs = git(&remote, &["for-each-ref", "--format=%(refname)"]);
    assert!(!refs.contains(&format!("ignite/{id}")), "{refs}");

    let landing = "2026-12-25T10:00:00Z";
    let end = json!({ "ticket": id, "step": { "step": "end", "landing": landing } });
    let path = "/landing-protection";
    let ended = hubs.cloud("POST", path, work, end.to_string().as_bytes());
    assert_eq!(ended.status, 200, "{}", ended.text());
    let refs = git(&remote, &["for-each-ref", "--format=%(refname)"]);
    assert!(!refs.contains(&protected), "{refs}");
}
