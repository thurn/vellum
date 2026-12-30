use std::path::Path;

use ignite_core::dispatch::JUSTICIAR;
use ignite_core::ids::Commit;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{DependencyNote, ReleaseCause};
use ignite_core::protocol::tickets::{Edge, EdgeKind, LandedWork};

use super::fakes::{World, id, session, ticket};
use super::{BriefVerb, CloseVerb, NEEDS_PERSON, ReleaseVerb, StartVerb, Target, lock};
use crate::server::Verb;

const WORKER: &str = "local_worker";

fn start(world: &World, args: &[&str], who: &str) -> ignite_core::protocol::client::Reply {
    StartVerb(world.claims.clone()).run(&world.ctx, &world.request("start", args, "/repo", who))
}

#[test]
fn the_brief_shows_what_a_landed_dependency_left() {
    let world = World::new();
    world.desk.add(ticket(
        "Tq.48",
        "Counter names, untap lock",
        "Edit `rust/scene/src/badges.rs` and its test.",
    ));
    world.desk.add(ticket("Tq.31", "Badge pool", ""));
    lock(&world.desk.needs).insert(
        id("Tq.48"),
        vec![DependencyNote {
            ticket: id("Tq.31"),
            title: "Badge pool".to_owned(),
            landed: Some(LandedWork {
                commits: vec![Commit::new("2f0c1d9e").unwrap()],
                files: vec!["rust/scene/src/pool.rs".to_owned()],
                note: "Badges draw from one record pool.\nMore detail.".to_owned(),
                ..LandedWork::default()
            }),
            close_reason: None,
        }],
    );
    let reply = start(&world, &["Tq.48"], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let lines: Vec<&str> = reply.text.lines().collect();
    assert_eq!(lines[0], "ticket   Tq.48  Counter names, untap lock");
    assert_eq!(lines[1], "tree     /trees/tree-01  at staging 8c1f2ab");
    assert!(
        reply
            .text
            .contains("title    ⚒️ [Tq.48] Counter names, untap lock")
    );
    assert!(reply.text.contains("files    rust/scene/src/badges.rs"));
    assert!(
        reply
            .text
            .contains("needs    Tq.31 landed 2f0c1d9: \"Badges draw from one record pool.\""),
        "{}",
        reply.text
    );
    assert!(reply.text.contains("touched rust/scene/src/pool.rs"));
    assert!(lines.last().unwrap().starts_with("next "));
    // The hub was asked for this session and the tree it leased.
    let claims = lock(&world.desk.claims);
    assert_eq!(claims[0].tree.as_str(), "tree-01");
    assert_eq!(claims[0].session, session(WORKER));
    // A ticket naming only a source file of unknown area is expected to compile.
    assert_eq!(lock(&world.trees.leases)[0], (id("Tq.48"), true));
}

#[test]
fn brief_prints_the_ticket_again_from_its_tree() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    start(&world, &["Tq.48"], WORKER);
    let req = world.request("brief", &[], "/trees/tree-01/rust", WORKER);
    let reply = BriefVerb(world.claims.clone()).run(&world.ctx, &req);
    assert_eq!(reply.exit, Exit::Success);
    assert!(reply.text.starts_with("ticket   Tq.48  Counter names"));
}

#[test]
fn a_second_session_starting_the_same_ticket_loses() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    assert_eq!(start(&world, &["Tq.48"], WORKER).exit, Exit::Success);
    let reply = start(&world, &["Tq.48"], "local_other");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    // The same session starting it again gets its brief, not a second tree.
    assert_eq!(start(&world, &["Tq.48"], WORKER).exit, Exit::Success);
    assert_eq!(lock(&world.trees.leases).len(), 1);
}

#[test]
fn a_lapsed_reservation_code_claims_nothing() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    lock(&world.desk.reservations).insert(id("Tq.48"), "7f3a".to_owned());
    let reply = start(&world, &["Tq.48", "--reservation", "0000"], WORKER);
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(lock(&world.desk.holders).is_empty());
    // The tree it leased for the claim is free again.
    assert_eq!(lock(&world.trees.resets).len(), 1);
    assert_eq!(lock(&world.trees.free).len(), 2);
    // A code for a ticket nobody reserved claims nothing either.
    world.desk.add(ticket("Tq.49", "Other", ""));
    let reply = start(&world, &["Tq.49", "--reservation=7f3a"], WORKER);
    assert_eq!(reply.exit, Exit::Conflict);
    // The live code claims it.
    let reply = start(&world, &["Tq.48", "--reservation", "7f3a"], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
}

#[test]
fn reserved_claims_prebuild_for_code_work_and_skip_diagnosis() {
    for (label, prebuilds) in [
        (Some(JUSTICIAR), false),
        (Some("fleet"), false),
        (Some("graph-repair"), false),
        (None, true),
    ] {
        let world = World::new();
        let mut reserved = ticket("Tq.48", "Inspect build scheduling", "");
        if let Some(label) = label {
            reserved.labels.push(label.to_owned());
        }
        reserved.cores = Some(4.0);
        world.desk.add(reserved);
        lock(&world.desk.reservations).insert(id("Tq.48"), "7f3a".to_owned());

        let reply = start(&world, &["Tq.48", "--reservation", "7f3a"], WORKER);

        assert_eq!(reply.exit, Exit::Success, "label {label:?}: {}", reply.text);
        assert_eq!(
            *lock(&world.trees.leases),
            [(id("Tq.48"), prebuilds)],
            "label {label:?}"
        );
    }
}

#[test]
fn a_summary_files_an_adhoc_ticket() {
    let world = World::new();
    let reply = start(&world, &["Fix the flaky timer test"], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let claims = lock(&world.desk.claims);
    assert_eq!(
        claims[0].target,
        Target::Adhoc("Fix the flaky timer test".to_owned())
    );
    assert!(reply.text.contains("[Tadhoc.1] Fix the flaky timer test"));
    // The tree was leased under a placeholder before the hub numbered the ticket. It takes the
    // hub's number, or its landing is recorded against a ticket the hub has never heard of: on
    // 2026-11-18 a landed change logged "Unknown ticket adhoc20261118141021392" again and again.
    let renamed = lock(&world.trees.renamed).clone();
    assert_eq!(renamed.len(), 1);
    assert_eq!(renamed[0].1.as_str(), "Tadhoc.1");
}

#[test]
fn start_needs_a_session_and_a_ticket() {
    let world = World::new();
    let mut req = world.request("start", &["Tq.48"], "/repo", WORKER);
    req.session = None;
    let reply = StartVerb(world.claims.clone()).run(&world.ctx, &req);
    assert_eq!(reply.exit, Exit::Usage);
    assert_eq!(start(&world, &[], WORKER).exit, Exit::Usage);
    assert_eq!(
        start(&world, &["Tq.48", "--bogus", "x"], WORKER).exit,
        Exit::Usage
    );
    // An unknown ticket is a usage error and leaves no tree leased.
    assert_eq!(start(&world, &["Tq.99"], WORKER).exit, Exit::Usage);
    assert_eq!(lock(&world.trees.free).len(), 2);
}

#[test]
fn a_full_machine_answers_with_a_handle() {
    let world = World::new();
    for n in 1..=3 {
        world.desk.add(ticket(&format!("Tq.{n}"), "x", ""));
    }
    start(&world, &["Tq.1"], "local_a");
    start(&world, &["Tq.2"], "local_b");
    let reply = start(&world, &["Tq.3"], "local_c");
    assert_eq!(reply.exit, Exit::Running);
    assert!(reply.handle.is_some());
    assert!(lock(&world.desk.holders).get(&id("Tq.3")).is_none());
}

fn release(world: &World, args: &[&str], who: &str) -> ignite_core::protocol::client::Reply {
    let req = world.request("release", args, "/trees/tree-01", who);
    ReleaseVerb(world.claims.clone()).run(&world.ctx, &req)
}

#[test]
fn release_needs_a_capability_records_its_label() {
    let world = World::new();
    world.desk.add(ticket("Tq.49", "Needs the recordings", ""));
    start(&world, &["Tq.49"], WORKER);
    let reply = release(
        &world,
        &["--needs", "arena", "-m", "No indexes here"],
        WORKER,
    );
    assert_eq!(reply.exit, Exit::Success);
    assert_eq!(
        lock(&world.desk.releases)[0].needs.as_deref(),
        Some("needs:arena")
    );
}

#[test]
fn release_refuses_an_unknown_need_and_lists_the_capabilities() {
    let world = World::new();
    world.desk.add(ticket("Tq.50", "Needs something", ""));
    start(&world, &["Tq.50"], WORKER);
    let reply = release(&world, &["--needs", "teleporter", "-m", "x"], WORKER);
    assert_eq!(reply.exit, Exit::Usage);
    assert!(reply.text.contains("arena, fleet"), "{}", reply.text);
    assert!(lock(&world.desk.releases).is_empty());
}

#[test]
fn release_await_tip_sends_the_hub_a_distinct_cause() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Recover verification", ""));
    start(&world, &["Tq.48"], WORKER);
    let reply = release(&world, &["--await-tip", "-m", "Repairs landed"], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let releases = lock(&world.desk.releases);
    assert_eq!(releases[0].cause, ReleaseCause::AwaitTip);
    assert_eq!(releases[0].note, "Repairs landed");
}

#[test]
fn released_uncommitted_work_comes_back_at_the_next_start() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    start(&world, &["Tq.48"], WORKER);
    world.trees.touch("tree-01", "src/half_done.rs");
    let reply = release(
        &world,
        &["-m", "Needs the new pool first.", "--needs", "macos"],
        WORKER,
    );
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .starts_with("saved    1 commit and 1 uncommitted file as ignite/Tq.48")
    );
    assert!(
        reply
            .text
            .contains("released Tq.48; tree-01 is free; do not use this path again")
    );
    assert!(reply.text.contains("title    ⛔ [Tq.48] Counter names"));
    let releases = lock(&world.desk.releases).clone();
    assert_eq!(releases[0].note, "Needs the new pool first.");
    assert_eq!(releases[0].needs.as_deref(), Some("macos"));
    assert_eq!(releases[0].saved.uncommitted, ["src/half_done.rs"]);
    // The worker gave the ticket up itself, which the hub counts against the ticket.
    assert_eq!(releases[0].cause, ReleaseCause::GaveUp);
    // The tree is no longer the session's.
    assert_eq!(release(&world, &["-m", "again"], WORKER).exit, Exit::Usage);

    let reply = start(&world, &["Tq.48"], "local_next");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains(
            "resumes  ignite/Tq.48: 1 commit by local_old; the last is unfinished work saved at \
             release"
        ),
        "{}",
        reply.text
    );
    let files = lock(&world.trees.files).clone();
    assert_eq!(files.values().next().unwrap(), &["src/half_done.rs"]);
}

#[test]
fn a_tree_behind_the_tip_is_reported_on_its_own_base() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    *lock(&world.trees.base) = Some(Commit::new("b".repeat(40)).unwrap());

    // The first brief and the one a repeated `start` prints both name the base.
    for _ in 0..2 {
        let reply = start(&world, &["Tq.48"], WORKER);
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(
            reply.text.contains("on bbbbbbb, behind staging "),
            "{}",
            reply.text
        );
        assert!(reply.text.contains("`ignite sync`"), "{}", reply.text);
        assert_eq!(reply.json.unwrap()["base"], "b".repeat(40));
    }
}

#[test]
fn a_release_whose_push_fails_keeps_the_ticket() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    start(&world, &["Tq.48"], WORKER);
    *lock(&world.trees.save_fails) = true;
    let reply = release(&world, &["-m", "stuck"], WORKER);
    assert_eq!(reply.exit, Exit::Unreachable, "{}", reply.text);
    assert!(lock(&world.desk.releases).is_empty());
    assert!(lock(&world.trees.resets).is_empty());
    assert_eq!(
        lock(&world.desk.holders).get(&id("Tq.48")),
        Some(&session(WORKER))
    );
    // The session still holds the tree and can release once the push goes through.
    *lock(&world.trees.save_fails) = false;
    assert_eq!(
        release(&world, &["-m", "stuck"], WORKER).exit,
        Exit::Success
    );
}

#[test]
fn release_and_close_refuse_other_sessions_and_bad_arguments() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    start(&world, &["Tq.48"], WORKER);
    assert_eq!(
        release(&world, &["-m", "x"], "local_other").exit,
        Exit::Conflict
    );
    assert_eq!(
        release(&world, &["--needs", NEEDS_PERSON], WORKER).exit,
        Exit::Usage
    );
    let close = |args: &[&str]| {
        let req = world.request("close", args, "/trees/tree-01", WORKER);
        CloseVerb(world.claims.clone()).run(&world.ctx, &req)
    };
    assert_eq!(close(&[]).exit, Exit::Usage);
    assert!(lock(&world.desk.releases).is_empty());
    assert!(lock(&world.desk.closes).is_empty());
}

#[test]
fn close_frees_the_tree_and_drops_the_saved_branch() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    lock(&world.trees.saved).insert(id("Tq.48"), Vec::new());
    start(&world, &["Tq.48"], WORKER);
    let req = world.request(
        "close",
        &["-m", "Already done by Tq.31."],
        "/trees/tree-01",
        WORKER,
    );
    let reply = CloseVerb(world.claims.clone()).run(&world.ctx, &req);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .starts_with("closed   Tq.48: Already done by Tq.31.; tree-01 is free")
    );
    assert!(reply.text.contains("title    ✅ [Tq.48] Counter names"));
    assert_eq!(
        lock(&world.desk.closes)[0],
        (id("Tq.48"), "Already done by Tq.31.".to_owned())
    );
    assert!(lock(&world.trees.saved).is_empty());
    assert_eq!(lock(&world.trees.free).len(), 2);
}

#[test]
fn release_after_a_hand_close_frees_the_tree() {
    let world = World::new();
    world.desk.add(ticket("Tq.60", "Counter names", ""));
    start(&world, &["Tq.60"], WORKER);
    world.desk.close_by_hand("Tq.60");
    let reply = release(&world, &["-m", "Done."], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .starts_with("closed   Tq.60 was already closed; tree-01 freed"),
        "{}",
        reply.text
    );
    assert_eq!(lock(&world.trees.free).len(), 2);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_none());
}

#[test]
fn close_after_a_hand_close_frees_the_tree() {
    let world = World::new();
    world.desk.add(ticket("Tq.61", "Counter names", ""));
    start(&world, &["Tq.61"], WORKER);
    world.desk.close_by_hand("Tq.61");
    let req = world.request("close", &["-m", "Again."], "/trees/tree-01", WORKER);
    let reply = CloseVerb(world.claims.clone()).run(&world.ctx, &req);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("was already closed; tree-01 freed"));
    assert_eq!(lock(&world.trees.free).len(), 2);
}

#[test]
fn the_tick_frees_the_tree_of_a_hand_closed_ticket() {
    let world = World::new();
    world.desk.add(ticket("Tq.63", "Counter names", ""));
    start(&world, &["Tq.63"], WORKER);
    world.claims.tick(&world.ctx);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_some());
    world.desk.close_by_hand("Tq.63");
    world.claims.tick(&world.ctx);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_none());
    assert_eq!(lock(&world.trees.free).len(), 2);
}

#[test]
fn a_review_ticket_names_its_guide() {
    let world = World::new();
    let mut review = ticket("Tq.50", "Review landing", "");
    review.labels = vec!["review".to_owned()];
    world.desk.add(review);
    let reply = start(&world, &["Tq.50"], WORKER);
    assert!(
        reply.text.contains("guide    ignite guide review"),
        "{}",
        reply.text
    );
}

#[test]
fn a_regression_ticket_is_titled_with_the_fire_engine() {
    let world = World::new();
    let mut regression = ticket("Tq.51", "Regression: copied face aura", "");
    regression.labels = vec!["regression".to_owned()];
    world.desk.add(regression);
    let reply = start(&world, &["Tq.51"], WORKER);
    assert!(
        reply
            .text
            .contains("title    🚒 [Tq.51] Regression: copied face aura"),
        "{}",
        reply.text
    );
}

#[test]
fn a_justiciar_ticket_names_its_guide_and_is_titled_with_fire() {
    let world = World::new();
    let mut emergency = ticket("Tq.52", "master has not moved for 4 hours", "");
    emergency.labels = vec!["justiciar".to_owned(), "hub".to_owned()];
    world.desk.add(emergency);
    let reply = start(&world, &["Tq.52"], WORKER);
    assert!(
        reply.text.contains("guide    ignite guide justiciar"),
        "{}",
        reply.text
    );
    assert!(
        reply
            .text
            .contains("title    🔥 [Tq.52] master has not moved"),
        "{}",
        reply.text
    );
}

#[test]
fn a_tree_whose_reset_failed_after_a_refused_claim_is_reset_by_a_later_tick() {
    let world = World::new();
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    lock(&world.desk.reservations).insert(id("Tq.48"), "7f3a".to_owned());
    *lock(&world.trees.reset_fails) = true;
    let reply = start(&world, &["Tq.48", "--reservation", "0000"], WORKER);
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("reset"), "{}", reply.text);
    assert_eq!(lock(&world.trees.free).len(), 1);

    // The reset still fails on the tick, and is tried again.
    world.claims.tick(&world.ctx);
    assert_eq!(lock(&world.trees.free).len(), 1);
    *lock(&world.trees.reset_fails) = false;
    world.claims.tick(&world.ctx);
    assert_eq!(lock(&world.trees.free).len(), 2);
    // Once it worked, it is not reset again.
    world.claims.tick(&world.ctx);
    assert_eq!(lock(&world.trees.resets).len(), 1);
}

#[test]
fn a_ticket_whose_tree_was_freed_by_a_landing_is_no_longer_held() {
    use ignite_store::local::{rows, trees as tree_rows};
    let path = ignite_core::test_files::temp_dir()
        .join(format!("ignite-claim-landed-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let world = World::with_db(ignite_store::local::open(&path).unwrap());
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    assert_eq!(start(&world, &["Tq.48"], WORKER).exit, Exit::Success);
    let conn = ignite_store::local::open(&path).unwrap();
    tree_rows::upsert(
        &conn,
        &rows::Tree {
            id: "tree-01".to_owned(),
            path: "/trees/tree-01".to_owned(),
            kind: "ticket".to_owned(),
            ticket: Some("Tq.48".to_owned()),
            session: Some(WORKER.to_owned()),
            branch: Some("ignite/Tq.48".to_owned()),
            built_commit: None,
            leased_at: None,
            last_used: None,
            owner: None,
            landing_refused_by_freeze: false,
            verifies_staging: false,
            state: tree_rows::State::Leased.as_str().to_owned(),
        },
    )
    .unwrap();
    assert!(world.claims.holder("/trees/tree-01".as_ref()).is_some());

    // The landing frees the tree through the build trees, not through the claims.
    tree_rows::release(&conn, "tree-01", None, "t").unwrap();

    assert!(world.claims.holder("/trees/tree-01".as_ref()).is_none());
    drop(conn);
    let _ = std::fs::remove_file(&path);
}

/// Adds `ticket` depending on `dependencies`, each landed as the given commit.
fn depend(world: &World, ticket: &str, dependencies: &[(&str, &str)]) {
    world.desk.add(ticket_with_edges(ticket, dependencies));
    for (dependency, commit) in dependencies {
        let mut landed = ticket_of(dependency);
        landed.landed = Some(LandedWork {
            commits: vec![Commit::new(*commit).unwrap()],
            files: Vec::new(),
            note: "landed".to_owned(),
            ..LandedWork::default()
        });
        world.desk.add(landed);
    }
    let mut details = lock(&world.desk.details);
    details.get_mut(&id(ticket)).unwrap().edges = dependencies
        .iter()
        .map(|(dependency, _)| Edge {
            src: id(ticket),
            dst: id(dependency),
            kind: EdgeKind::Blocks,
            external: false,
        })
        .collect();
}

fn ticket_of(text: &str) -> ignite_core::protocol::tickets::Ticket {
    ticket(text, "A dependency", "")
}

fn ticket_with_edges(
    text: &str,
    _dependencies: &[(&str, &str)],
) -> ignite_core::protocol::tickets::Ticket {
    ticket(text, "Depends on others", "")
}

fn tree_line(reply: &ignite_core::protocol::client::Reply) -> &str {
    reply.text.lines().nth(1).unwrap()
}

#[test]
fn a_tree_starts_at_the_newest_staging_tip() {
    let world = World::new();
    // The tip has moved past whatever a tip round last checked; the tree still starts there.
    world
        .git
        .set_tip("staging", Commit::new("9d2e7c41").unwrap());
    world.desk.add(ticket("Tq.1", "Plain", ""));
    let reply = start(&world, &["Tq.1"], WORKER);
    assert_eq!(
        tree_line(&reply),
        "tree     /trees/tree-01  at staging 9d2e7c4"
    );
}

#[test]
fn a_ticket_with_landed_dependencies_starts_at_the_staging_tip() {
    let world = World::new();
    depend(
        &world,
        "Tq.9",
        &[("Tq.1", "aaaa1111"), ("Tq.2", "bbbb2222")],
    );
    // Every landing is on `staging`, so the tip holds both dependencies' code.
    let reply = start(&world, &["Tq.9"], WORKER);
    assert_eq!(
        tree_line(&reply),
        "tree     /trees/tree-01  at staging 8c1f2ab"
    );
    assert!(!reply.text.contains("note "), "{}", reply.text);
}

#[test]
fn the_brief_of_a_reverted_ticket_starts_with_how_to_apply_its_work_again() {
    let world = World::new();
    let mut reverted = ticket("Tq.48", "Counter names", "");
    reverted.metadata.insert(
        "reverted".to_owned(),
        serde_json::json!({
            "revert": "abcdef0123456789", "landed": ["1111111"], "checks": ["rust:a::b"],
        }),
    );
    world.desk.add(reverted);
    let reply = start(&world, &["Tq.48"], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The line right after the title says the work is gone from the tip, so a worker who reads
    // only the start of the brief does not land the fix alone.
    assert_eq!(
        reply.text.lines().nth(1),
        Some(
            "reverted This ticket's work is no longer on the tip: abcdef0123 reverted it, so your \
             landing must apply it again with `git revert --no-edit abcdef0123456789` together \
             with the fix. Checks failed at the tip: rust:a::b."
        ),
        "{}",
        reply.text
    );
    assert!(
        reply.text.contains("guide    ignite guide reverted"),
        "{}",
        reply.text
    );
    // A ticket that was never reverted prints no such line.
    world.desk.add(ticket("Tq.49", "Other", ""));
    let plain = start(&world, &["Tq.49"], "local_other");
    assert!(!plain.text.contains("reverted"), "{}", plain.text);
}

/// A gate that refuses `local_released` every ticket but `Tq.50`, as the daemon refuses a
/// worker whose ticket Ignite released until it hands that worker one.
struct Gate;

impl super::StartGate for Gate {
    fn refuse_start(
        &self,
        session: &ignite_core::ids::SessionId,
        ticket: Option<&ignite_core::ids::TicketId>,
    ) -> Option<String> {
        let handed = ticket.is_some_and(|t| t.as_str() == "Tq.50");
        (session.as_str() == "local_released" && !handed).then(|| "refused  stop now".to_owned())
    }
}

#[test]
fn the_gate_refuses_a_start_before_leasing_a_tree() {
    let world = World::new();
    world.claims.gate_starts(std::sync::Arc::new(Gate));
    world.desk.add(ticket("Tq.48", "Counter names", ""));
    world.desk.add(ticket("Tq.50", "Handed on", ""));
    for args in [&["Tq.48"][..], &["Fix the flaky timer test"][..]] {
        let reply = start(&world, args, "local_released");
        assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
        assert_eq!(reply.text, "refused  stop now");
    }
    assert!(lock(&world.trees.leases).is_empty());
    assert!(lock(&world.desk.claims).is_empty());
    let reply = start(&world, &["Tq.50"], "local_released");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(start(&world, &["Tq.48"], WORKER).exit, Exit::Success);
}

#[test]
fn a_ticket_reopened_at_the_hub_can_be_started_by_another_session() {
    // A worker closed a regression with `ignite ticket close`, and upkeep reopened it seconds
    // later because a check still failed, before any tick freed the worker's tree. Every other
    // worker handed the ticket was refused as "held by another session in tree-01".
    let world = World::new();
    world.desk.add(ticket("Tq.70", "Counter names", ""));
    start(&world, &["Tq.70"], WORKER);
    world.trees.touch("tree-01", "rust/src/fix.rs");
    world.desk.reopen("Tq.70");
    let reply = start(&world, &["Tq.70"], "local_other");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The old tree's work was saved before the tree was freed, and the new start resumed it.
    assert_eq!(lock(&world.trees.resets).len(), 1);
    assert_eq!(
        lock(&world.desk.holders).get(&id("Tq.70")),
        Some(&session("local_other"))
    );
    let (_, ticket, holder) = world
        .claims
        .holder(Path::new("/trees/tree-01"))
        .expect("the new start leased the freed tree");
    assert_eq!((ticket, holder), (id("Tq.70"), session("local_other")));
    assert_eq!(
        lock(&world.trees.files).get(&super::TreeId::new("tree-01").unwrap()),
        Some(&vec!["rust/src/fix.rs".to_owned()])
    );
}

#[test]
fn a_ticket_the_hub_still_holds_is_refused_to_another_session() {
    let world = World::new();
    world.desk.add(ticket("Tq.71", "Counter names", ""));
    start(&world, &["Tq.71"], WORKER);
    let reply = start(&world, &["Tq.71"], "local_other");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("held by another session in tree-01"));
    assert!(lock(&world.trees.resets).is_empty());
}

#[test]
fn release_of_a_ticket_reopened_at_the_hub_frees_the_tree() {
    // The hub answers 409 "not held by" because the reopen cleared the assignee. That answer
    // proves the hold is gone, so the tree is freed instead of staying leased forever.
    let world = World::new();
    world.desk.add(ticket("Tq.72", "Counter names", ""));
    start(&world, &["Tq.72"], WORKER);
    world.trees.touch("tree-01", "rust/src/fix.rs");
    world.desk.reopen("Tq.72");
    let reply = release(&world, &["-m", "Giving up."], WORKER);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("no longer yours"), "{}", reply.text);
    assert_eq!(lock(&world.trees.free).len(), 2);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_none());
    // The work is saved for whoever works the ticket next; the hub recorded no release.
    assert!(lock(&world.trees.saved).contains_key(&id("Tq.72")));
    assert!(lock(&world.desk.releases).is_empty());
}

#[test]
fn the_tick_frees_the_tree_of_a_ticket_reopened_at_the_hub() {
    let world = World::new();
    world.desk.add(ticket("Tq.73", "Counter names", ""));
    start(&world, &["Tq.73"], WORKER);
    world.claims.tick(&world.ctx);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_some());
    world.desk.reopen("Tq.73");
    world.claims.tick(&world.ctx);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_none());
    assert_eq!(lock(&world.trees.free).len(), 2);
}

#[test]
fn a_tree_whose_claim_the_hub_released_for_silence_is_kept_until_the_hub_answers() {
    let world = World::new();
    world.desk.add(ticket("Tq.74", "Counter names", ""));
    start(&world, &["Tq.74"], WORKER);
    // The hub released the claim while this machine was silent, and nobody took it since.
    world.desk.reopen("Tq.74");
    lock(&world.desk.details)
        .get_mut(&id("Tq.74"))
        .unwrap()
        .ticket
        .metadata
        .insert(
            ignite_core::protocol::returning::RELEASED_OFFLINE_KEY.to_owned(),
            serde_json::json!({"machine": world.ctx.machine, "session": WORKER,
                "at": "1970-01-01T00:00:00Z"}),
        );
    world.claims.tick(&world.ctx);
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_some());

    // The heartbeat's reply says another worker took it: the work is saved and the tree freed.
    let branch = world.claims.free_lost(&session(WORKER), &id("Tq.74"));
    assert_eq!(branch.unwrap().as_deref(), Some("ignite/Tq.74"));
    assert!(world.claims.holder(Path::new("/trees/tree-01")).is_none());
    assert!(
        lock(&world.desk.releases).is_empty(),
        "the hub is not asked"
    );
}
