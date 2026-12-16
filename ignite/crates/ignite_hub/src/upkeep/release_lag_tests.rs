//! Upkeep files one ticket when the release ref lacks a landing of Ignite's released source for
//! half an hour, and nothing for a landing the release holds or one outside that source.

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::fakes::FakeClock;
use ignite_core::ids::Commit;
use ignite_core::protocol::tickets::{Status, Ticket, TicketQuery, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets};

use super::super::Upkeep;
use super::super::staging_landings_tests::{GitRepos, git};
use super::super::tests::{apply, create};
use super::{CATEGORY, RELEASE_LAG_SECONDS};
use crate::staging_landings::{ReleaseRef, StagingRepo};

const RELEASE: &str = "refs/ignite/release";

fn staging(repos: &GitRepos) -> StagingRepo {
    StagingRepo {
        release: Some(ReleaseRef {
            name: RELEASE.to_owned(),
            family: "self".to_owned(),
        }),
        ..repos.staging()
    }
}

/// Points the remote's release ref at `commit`.
fn release(repos: &GitRepos, commit: &str) {
    git(
        &repos.worker_checkout,
        &[
            "push",
            "--quiet",
            "--force",
            "origin",
            &format!("{commit}:{RELEASE}"),
        ],
    );
}

/// Records that a ticket landed `commit`, which changed `file`, from `machine` at `now`.
fn landed(
    conn: &mut Connection,
    commit: &Commit,
    file: &str,
    machine: &str,
    now: Timestamp,
) -> String {
    let id = apply(
        conn,
        vec![create("Change", TicketType::Task, None, &[])],
        now,
    )
    .remove(0);
    let work = json!({"commits": [commit], "files": [file], "note": "fix: change"});
    conn.execute(
        "UPDATE tickets SET status = 'closed', landed = ?2, landed_at = ?3, machine = ?4
         WHERE id = ?1",
        params![id, work.to_string(), now.to_string(), machine],
    )
    .unwrap();
    id
}

fn lag_tickets(conn: &Connection, now: Timestamp) -> Vec<Ticket> {
    tickets::list(conn, &TicketQuery::default(), now)
        .unwrap()
        .into_iter()
        .filter(|ticket| {
            ticket
                .metadata
                .get(super::super::filing::FAULT_KEY)
                .is_some_and(|fault| fault.to_string().contains(CATEGORY))
        })
        .collect()
}

#[test]
fn a_landing_the_release_lacks_for_half_an_hour_files_one_ticket() {
    let repos = GitRepos::new("release-lag");
    let clock = FakeClock::new(Timestamp::parse("2026-12-14T03:13:17Z").unwrap());
    let mut conn = hub::open_in_memory().unwrap();
    let init = git(&repos.worker_checkout, &["rev-parse", "HEAD"]);
    release(&repos, &init);
    let commit = repos.push_commit("ignite/crates/ignite_hub/src/lib.rs", "fix: group requests");
    let id = landed(
        &mut conn,
        &commit,
        "ignite/crates/ignite_hub/src/lib.rs",
        "cloud-cse_1",
        clock.now(),
    );
    let mut upkeep = Upkeep::new(None).unwrap().with_staging(staging(&repos));

    clock.advance(RELEASE_LAG_SECONDS - 60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(lag_tickets(&conn, clock.now()).is_empty());

    clock.advance(120.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let filed = lag_tickets(&conn, clock.now());
    assert_eq!(filed.len(), 1, "{filed:?}");
    assert_eq!(filed[0].status, Status::Open);
    assert_eq!(
        filed[0].title,
        format!("{RELEASE} lacks 1 landed change to Ignite")
    );
    assert!(filed[0].body.contains(&id), "{}", filed[0].body);
    assert!(
        filed[0].body.contains("queued no release"),
        "{}",
        filed[0].body
    );
    assert!(
        filed[0]
            .body
            .contains(&format!("git push origin {commit}:{RELEASE}")),
        "{}",
        filed[0].body
    );

    // Once the release holds the landing, a new pass files nothing more.
    release(&repos, commit.as_str());
    let before = filed[0].version;
    clock.advance(600.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let after = lag_tickets(&conn, clock.now());
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].version, before);
}

#[test]
fn a_released_landing_or_one_outside_ignites_source_files_nothing() {
    let repos = GitRepos::new("release-lag-none");
    let clock = FakeClock::new(Timestamp::parse("2026-12-14T03:13:17Z").unwrap());
    let mut conn = hub::open_in_memory().unwrap();
    let released = repos.push_commit("ignite/crates/ignite_core/src/lib.rs", "fix: released");
    release(&repos, released.as_str());
    landed(
        &mut conn,
        &released,
        "ignite/crates/ignite_core/src/lib.rs",
        "m-1",
        clock.now(),
    );
    let manifest = repos.push_commit("ignite/checks/rust.toml", "chore: a check manifest");
    landed(
        &mut conn,
        &manifest,
        "ignite/checks/rust.toml",
        "cloud-cse_2",
        clock.now(),
    );
    let docs = repos.push_commit("docs/ignite.md", "docs: Ignite");
    landed(
        &mut conn,
        &docs,
        "docs/ignite.md",
        "cloud-cse_3",
        clock.now(),
    );
    let mut upkeep = Upkeep::new(None).unwrap().with_staging(staging(&repos));

    clock.advance(2.0 * RELEASE_LAG_SECONDS);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert!(lag_tickets(&conn, clock.now()).is_empty());
}

#[test]
fn an_active_train_reports_continuous_hub_lag_until_the_hub_catches_up() {
    use crate::routes::dispatch::set_hub_version;
    use crate::staging_landings::StagingCheck;
    use ignite_core::tipround::shared::train::LandingGroup;
    use ignite_store::hub::train;

    let repos = GitRepos::new("train-hub-lag");
    let config = staging(&repos);
    let mut conn = hub::open_in_memory().unwrap();
    let now = Timestamp::EPOCH;
    let initial = repos.push_commit("ignite/crates/ignite_daemon/src/lib.rs", "feat: initial");
    let first = repos.push_commit("ignite/crates/ignite_daemon/src/lib.rs", "fix: update");
    release(&repos, first.as_str());
    set_hub_version(&conn, initial.as_str()).unwrap();
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    train::start(
        &tx,
        &initial,
        now,
        &first,
        &[LandingGroup {
            receipt: first.clone(),
            accepted_at: now,
            commits: vec![first.clone()],
            tickets: vec![],
            dependents: vec![],
        }],
        now,
    )
    .unwrap();
    tx.commit().unwrap();
    let observe = |conn: &mut Connection, seconds| {
        let at = now.plus_seconds(seconds);
        super::file(conn, &mut StagingCheck::new(&config), at).unwrap();
        train::report(conn, None, at).unwrap().unwrap()
    };
    assert!(observe(&mut conn, 0.0).hub_lag.is_none());
    assert!(observe(&mut conn, 1800.0).hub_lag.is_none());
    let latest = repos.push_commit(
        "ignite/crates/ignite_daemon/src/lib.rs",
        "fix: another update",
    );
    release(&repos, latest.as_str());
    let report = observe(&mut conn, 1801.0);
    assert!(
        report
            .lines()
            .iter()
            .any(|line| line.contains(&format!("hub runs {initial}"))
                && line.contains(latest.as_str())
                && line.contains("Pacific"))
    );
    set_hub_version(&conn, latest.as_str()).unwrap();
    assert!(observe(&mut conn, 1810.0).hub_lag.is_none());
    set_hub_version(&conn, initial.as_str()).unwrap();
    assert!(observe(&mut conn, 1820.0).hub_lag.is_none());
}
