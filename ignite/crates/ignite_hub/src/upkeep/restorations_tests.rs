//! A menu change that one release train excluded and a later train shipped, together with a
//! separate landing that guards its unused import.

use ignite_core::config::Os;
use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::reverted::Mark;
use ignite_core::protocol::tickets::TicketType;
use ignite_core::tipround::shared::train::{BranchDisposition, Phase, Pin, Record, TrainId};
use ignite_core::traits::Clock;
use ignite_store::hub::open_in_memory;
use rusqlite::params;
use serde_json::json;

use super::*;
use crate::routes::dispatch::tests::{claim, post};
use crate::upkeep::staging_landings_tests::{GitRepos, git};
use crate::upkeep::tests::{apply, create, start, ticket};
use crate::upkeep::train_repairs::tests::register;

const MENU: &str = "src/menu.rs";
const BASE: &str = "mod deck;\n\nfn title() {}\n";
const MENUS: &str = "mod deck;\nuse modes::run_with_modes;\n\nfn title() {}\nfn host_menu() {}\n";
const GUARDED: &str =
    "mod deck;\n#[cfg(test)]\nuse modes::run_with_modes;\n\nfn title() {}\nfn host_menu() {}\n";

/// Train 1 excluded the menus, whose ticket is `id`. The guard landed under another ticket, was
/// nominated, and passed the original check on train 2, which moved `master`.
struct World {
    conn: Connection,
    repos: GitRepos,
    now: Timestamp,
    id: String,
    menus: Commit,
    guard: Commit,
}

impl World {
    fn new(name: &str) -> Self {
        let now = start().now();
        let mut conn = open_in_memory().unwrap();
        register(&conn, "m-1", now);
        let id = apply(
            &mut conn,
            vec![create("Build the menus", TicketType::Task, None, &[])],
            now,
        )
        .remove(0);
        let repos = GitRepos::new(name);
        let base = commit(&repos, BASE, "base");
        let menus = commit(&repos, MENUS, "feat: menus");
        let guard = commit(&repos, GUARDED, "fix: guard the import");
        push(&repos, &guard, "master");
        let world = Self {
            conn,
            repos,
            now,
            id,
            menus,
            guard,
        };
        world.train(1, Phase::Complete, &base, &[&world.menus]);
        let excluded = world.decision(1, &world.menus, &base, None);
        world.decide(&excluded);
        world.train(
            2,
            Phase::Complete,
            &world.guard,
            &[&world.menus, &world.guard],
        );
        world.decide(&world.decision(2, &world.menus, &world.guard, Some(&world.guard)));
        let mark = json!({
            "revert": "92bcf3cded", "range": true, "retained": true, "landed": [world.menus],
            "checks": ["client:typecheck"], "group": world.group(&world.menus),
            "decision": excluded,
        });
        world
            .conn
            .execute(
                "UPDATE tickets SET metadata = json_set(metadata, '$.reverted', json(?2))
                 WHERE id = ?1",
                params![world.id, mark.to_string()],
            )
            .unwrap();
        world
    }

    fn group(&self, receipt: &Commit) -> LandingGroup {
        LandingGroup {
            receipt: receipt.clone(),
            accepted_at: self.now,
            commits: vec![receipt.clone()],
            tickets: vec![(self.id.parse().unwrap(), None)],
            dependents: Vec::new(),
        }
    }

    /// Records release train `id`, whose head is `head`, with one landing per receipt.
    fn train(&self, id: u32, phase: Phase, head: &Commit, receipts: &[&Commit]) {
        let record = Record {
            pin: pin(id, head),
            expected_master: head.clone(),
            cutoff: self.now,
            cut: head.clone(),
            started_at: self.now,
            phase,
            blocked: None,
            verification_blocks: std::collections::BTreeMap::new(),
            broken_build: None,
            first_failure_at: None,
            defer_at: None,
            escalate_at: self.now,
            exclusion_conflict: None,
            owed: Vec::new(),
            retired: false,
        };
        self.conn
            .execute(
                "INSERT OR REPLACE INTO train_records(id, record_json) VALUES (?1, ?2)",
                params![id, json!(record).to_string()],
            )
            .unwrap();
        for (position, receipt) in (0_u32..).zip(receipts) {
            self.conn
                .execute(
                    "INSERT INTO train_groups(train, position, receipt, group_json)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![
                        id,
                        position,
                        receipt.as_str(),
                        json!(self.group(receipt)).to_string()
                    ],
                )
                .unwrap();
        }
    }

    /// Train `id`'s decision about `source`: excluded, or shipped with `replacement`.
    fn decision(
        &self,
        id: u32,
        source: &Commit,
        head: &Commit,
        replacement: Option<&Commit>,
    ) -> Disposition {
        let applied =
            |other| replacement.map_or(other, |commit| BranchDisposition::Applied(commit.clone()));
        Disposition {
            pin: pin(id, head),
            source: source.clone(),
            train: applied(BranchDisposition::Removed("92bcf3cded".parse().unwrap())),
            staging: applied(BranchDisposition::Retained),
            owner: self.id.parse().unwrap(),
            evidence: vec![ResultKey {
                check: "client:typecheck".parse().unwrap(),
                hash: "d".repeat(64).parse().unwrap(),
                platform: Some(Os::Linux),
            }],
            verified_replacement: replacement.cloned(),
        }
    }

    fn decide(&self, decision: &Disposition) {
        self.conn
            .execute(
                "INSERT INTO train_dispositions(train, source, excluded, disposition_json)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    i64::try_from(decision.pin.train.0).unwrap(),
                    decision.source.as_str(),
                    decision.verified_replacement.is_none(),
                    json!(decision).to_string()
                ],
            )
            .unwrap();
    }

    fn settle(&mut self) {
        let repo = self.repos.staging();
        let mut check = StagingCheck::new(&repo);
        settle(&mut self.conn, Some(&mut check), self.now).unwrap();
    }

    fn proof(&self) -> Box<Proof> {
        let repo = self.repos.staging();
        match prove(&self.conn, Some(&repo), self.ticket()).unwrap() {
            Finding::Restored(proof) => proof,
            Finding::Unproven(why) => panic!("{why}"),
        }
    }

    fn unproven(&self) -> String {
        let repo = self.repos.staging();
        match prove(&self.conn, Some(&repo), self.ticket()).unwrap() {
            Finding::Restored(_) => panic!("the change counts as restored"),
            Finding::Unproven(why) => why,
        }
    }

    fn ticket(&self) -> Ticket {
        ticket(&self.conn, &self.id)
    }

    /// A worker claims the ticket, has its close refused for the mark, and gives it back.
    fn work_and_release(&mut self, session: &str) {
        let (status, reply) = post(
            &mut self.conn,
            "/claims",
            &claim(&self.id, session),
            self.now,
        );
        assert_eq!(status, 200, "{reply}");
        let release = json!({
            "ticket": self.id, "machine": "m-1", "session": session,
            "reason": "Finished. Only close was refused.", "restoration_refused": true,
        });
        let (status, reply) = post(&mut self.conn, "/release", &release, self.now);
        assert_eq!(status, 200, "{reply}");
    }

    /// Whether the pool may be offered the ticket.
    fn offered(&self) -> bool {
        let id: TicketId = self.id.parse().unwrap();
        !releases::offerable(&self.conn, vec![id])
            .unwrap()
            .is_empty()
    }

    fn justiciars(&self) -> Vec<String> {
        self.conn
            .prepare(
                "SELECT body FROM tickets t WHERE EXISTS
                 (SELECT 1 FROM json_each(t.labels) WHERE value = 'justiciar')",
            )
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    fn assert_still_marked(&self) {
        let ticket = self.ticket();
        assert_eq!(ticket.status, Status::Open);
        assert!(Mark::of(&ticket.metadata).is_some());
    }
}

fn pin(id: u32, head: &Commit) -> Pin {
    Pin {
        train: TrainId(id.into()),
        generation: 1,
        head: head.clone(),
    }
}

/// Commits `text` as the menu file and pushes it to staging.
fn commit(repos: &GitRepos, text: &str, message: &str) -> Commit {
    let dir = &repos.worker_checkout;
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join(MENU), text).unwrap();
    git(dir, &["add", MENU]);
    git(dir, &["commit", "--quiet", "-m", message]);
    git(dir, &["push", "--quiet", "origin", "staging"]);
    git(dir, &["rev-parse", "HEAD"]).parse().unwrap()
}

fn push(repos: &GitRepos, commit: &Commit, branch: &str) {
    let spec = format!("{commit}:refs/heads/{branch}");
    git(
        &repos.worker_checkout,
        &["push", "--quiet", "--force", "origin", &spec],
    );
}

#[test]
fn a_change_that_shipped_with_its_nominated_fix_closes_without_another_worker() {
    let mut world = World::new("restored");
    // Unrelated staging work after the train changes nothing.
    world.repos.push_commit("notes.txt", "later work");

    world.settle();

    let ticket = world.ticket();
    assert_eq!(ticket.status, Status::Closed);
    assert_eq!(Mark::of(&ticket.metadata), None);
    let reason = ticket.close_reason.unwrap();
    assert!(reason.contains(world.guard.as_str()), "{reason}");
    assert!(world.justiciars().is_empty());
}

#[test]
fn a_refused_close_holds_the_ticket_until_the_proof_closes_it() {
    let mut world = World::new("refused");
    world.work_and_release("local_a");
    assert!(!world.offered());

    world.settle();

    assert_eq!(world.ticket().status, Status::Closed);
    assert!(world.justiciars().is_empty());
}

#[test]
fn a_missing_guard_goes_to_one_justiciar_after_a_refused_close() {
    let mut world = World::new("no-guard");
    // Staging lost the guard and kept the menus.
    commit(&world.repos, MENUS, "revert: the guard");
    let why = world.unproven();
    assert!(why.contains("`staging`"), "{why}");
    assert!(why.contains(world.guard.as_str()), "{why}");
    // Until a worker has looked, the ticket is ordinary repair work.
    world.settle();
    world.assert_still_marked();
    assert!(world.offered() && world.justiciars().is_empty());

    world.work_and_release("local_a");
    assert!(!world.offered());
    world.settle();
    world.settle();

    world.assert_still_marked();
    assert!(!world.offered());
    let filed = world.justiciars();
    assert_eq!(filed.len(), 1);
    assert!(filed[0].contains(world.guard.as_str()), "{}", filed[0]);
    assert!(filed[0].contains("Only close was refused"), "{}", filed[0]);
}

#[test]
fn a_ticket_that_changes_after_the_proof_stays_open() {
    let mut world = World::new("version");
    let proof = world.proof();
    let changed = world
        .conn
        .execute(
            "UPDATE tickets SET version = version + 1 WHERE id = ?1",
            [&world.id],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(!close(&mut world.conn, &proof, world.now).unwrap());
    world.assert_still_marked();

    // A worker that claims the ticket keeps it, and upkeep leaves it alone.
    let proof = world.proof();
    let claim = claim(&world.id, "local_b");
    assert_eq!(post(&mut world.conn, "/claims", &claim, world.now).0, 200);
    assert!(!close(&mut world.conn, &proof, world.now).unwrap());
    world.settle();
    assert_eq!(world.ticket().status, Status::InProgress);
}

#[test]
fn a_release_that_changes_after_the_proof_leaves_the_ticket_open() {
    let mut world = World::new("release");
    let proof = world.proof();
    // The release branch goes back to the menus without the guard.
    push(&world.repos, &world.menus, "master");

    assert!(!close(&mut world.conn, &proof, world.now).unwrap());
    world.settle();

    world.assert_still_marked();
    assert!(world.unproven().contains("no longer contains"));
}

#[test]
fn a_later_exclusion_voids_the_proof() {
    for source in ["menus", "guard"] {
        let mut world = World::new(&format!("excluded-{source}"));
        let proof = world.proof();
        let source = match source {
            "menus" => world.menus.clone(),
            _ => world.guard.clone(),
        };
        world.train(3, Phase::Verifying, &world.guard, &[]);
        world.decide(&world.decision(3, &source, &world.guard, None));

        assert!(!close(&mut world.conn, &proof, world.now).unwrap());
        world.settle();
        world.assert_still_marked();
    }
}

#[test]
fn a_replacement_that_has_not_shipped_proves_nothing() {
    let mut world = World::new("promoting");
    world.train(2, Phase::Promoting, &world.guard, &[]);
    world.settle();
    world.assert_still_marked();
    assert!(world.unproven().contains("shipped it"));
}
