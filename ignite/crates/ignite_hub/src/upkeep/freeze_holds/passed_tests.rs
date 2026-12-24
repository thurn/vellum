//! A hold until a regression ticket closes also ends once the checks that stopped the held
//! landing pass on `staging`.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{NewResult, ResultCost, ResultKey};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, TicketFields};
use ignite_store::hub::{batch, results, tickets};

use super::HOLD_CHECKS;
use crate::routes::checks::baseline::{Request, RequestedCheck, VERIFICATION_KEY};
use crate::routes::dispatch::tests::{at, claim, file, open, post, register, release};
use crate::staging_landings::StagingCheck;
use crate::upkeep::filing::UPKEEP;
use crate::upkeep::freeze_holds::{self, HOLD_TICKET, TICKET_HOLD_LASTS_S};
use crate::upkeep::staging_landings_tests::{GitRepos, git};
use crate::upkeep::tests::ticket;
use crate::upkeep::{UpkeepReport, verifications};

fn key(check: &str, hash: char) -> ResultKey {
    ResultKey {
        check: check.parse().unwrap(),
        platform: None,
        hash: hash.to_string().repeat(64).parse().unwrap(),
    }
}

/// A finished ticket held until a regression ticket closes, which has `unit:mine`, `unit:also`
/// and `unit:other` on it. The held landing was refused for the checks of its request.
struct Held {
    repos: GitRepos,
    conn: Connection,
    id: String,
    regression: String,
    /// The `staging` commit where the landing saw its checks fail.
    failed_at: Commit,
}

impl Held {
    fn new(name: &str, refused_for: &[&str]) -> Self {
        let repos = GitRepos::new(name);
        let failed_at = git(&repos.worker_checkout, &["rev-parse", "HEAD"])
            .parse()
            .unwrap();
        let mut conn = open();
        register(&mut conn);
        let filed = file(
            &mut conn,
            &[("Finished work", &[], &[]), ("Regression", &[], &[])],
        );
        let (id, regression) = (filed[0].to_string(), filed[1].to_string());
        for check in ["unit:mine", "unit:also", "unit:other"] {
            conn.execute(
                "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
                 VALUES (?1, ?2, 'bad', 'good', 'open')",
                [check, &regression],
            )
            .unwrap();
        }
        let mut held = Self {
            repos,
            conn,
            id,
            regression,
            failed_at,
        };
        if !refused_for.is_empty() {
            held.request(refused_for);
        }
        assert_eq!(
            post(
                &mut held.conn,
                "/claims",
                &claim(&held.id, "local_a"),
                at(0.0)
            )
            .0,
            200
        );
        let mut body = release(&held.id, "local_a");
        body["hold"] = json!({"ticket": held.regression});
        let (status, reply) = post(&mut held.conn, "/release", &body, at(1.0));
        assert_eq!(status, 200, "{reply}");
        held
    }

    /// Files the closed request in which the fleet verified that `checks` fail on `staging`.
    fn request(&mut self, checks: &[&str]) {
        let request = Request {
            baseline: self.failed_at.clone(),
            landing: self.id.clone(),
            platform: None,
            checks: checks
                .iter()
                .map(|check| RequestedCheck {
                    key: key(check, 'a'),
                    candidate_hash: "c".repeat(64).parse().unwrap(),
                    hashed_at: None,
                    repair: None,
                    landings: Vec::new(),
                })
                .collect(),
            told: BTreeSet::new(),
        };
        let create = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                fields: TicketFields {
                    title: Some("Verify staging failures".to_owned()),
                    metadata: Some(BTreeMap::from([(
                        VERIFICATION_KEY.to_owned(),
                        json!(request),
                    )])),
                    ..TicketFields::default()
                },
                parent: None,
                deps: Vec::new(),
                request_key: None,
            }],
        };
        batch::apply(
            &mut self.conn,
            &create,
            UPKEEP.actor,
            UPKEEP.machine,
            at(0.0),
        )
        .unwrap();
        self.conn
            .execute(
                "UPDATE tickets SET status = 'closed', closed_at = ?1
                 WHERE title = 'Verify staging failures'",
                [at(0.5).to_string()],
            )
            .unwrap();
    }

    /// Records a run of `check` at `commit` by `verb` under `ticket`, `second` seconds in.
    fn run(
        &mut self,
        (verb, ticket): (&str, Option<&str>),
        check: &str,
        commit: &Commit,
        outcome: Outcome,
        second: u32,
    ) {
        let now = at(f64::from(second));
        self.conn
            .execute(
                "INSERT INTO records (machine, ticket, verb, class, family, queued_s, wall_s,
                                      cpu_s, peak_mb, commit_sha, ignite, at)
                 VALUES ('m-1', ?1, ?2, 'agent', 'unit', 0, 0, 0, 0, ?3, 'v', ?4)",
                params![ticket, verb, commit.as_str(), now.to_string()],
            )
            .unwrap();
        let hash = char::from_digit(second % 16, 16).unwrap();
        let result = NewResult {
            key: key(check, hash),
            outcome,
            machine: "m-1".parse().unwrap(),
            record: ignite_core::ids::RecordId(self.conn.last_insert_rowid().try_into().unwrap()),
            output: None,
            tail: None,
            cost: ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        };
        results::store(&mut self.conn, &[result], now).unwrap();
    }

    /// Whether upkeep's steps end the hold at `second`.
    fn ends(&mut self, second: u32) -> bool {
        let staging = self.repos.staging();
        let now = at(f64::from(second));
        let mut report = UpkeepReport::default();
        verifications::tend(
            &mut self.conn,
            Some(&mut StagingCheck::new(&staging)),
            now,
            &mut report,
        )
        .unwrap();
        freeze_holds::sync(&mut self.conn, now).unwrap();
        let held = ticket(&self.conn, &self.id);
        let ended = held.defer_until.is_none();
        assert_eq!(held.metadata.contains_key(HOLD_TICKET), !ended);
        ended
    }

    fn last_comment(&self) -> String {
        let comments = tickets::comments(&self.conn, &self.id).unwrap();
        comments.last().unwrap().text.clone()
    }
}

/// A regression ticket held a finished landing's check and nine others. Another landing fixed
/// the check in 43 minutes, and the hold lasted 6.4 hours more, until the others were fixed.
#[test]
fn a_hold_ends_when_the_checks_that_stopped_the_landing_pass_on_staging() {
    let mut held = Held::new("hold-checks", &["unit:mine", "unit:also"]);
    let text = held.last_comment();
    assert!(
        text.contains("`unit:mine`, `unit:also`") && !text.contains("unit:other"),
        "{text}"
    );
    let first = held.repos.push_commit("src/a.rs", "fix: one check");
    let second = held.repos.push_commit("src/b.rs", "fix: the other check");
    assert!(!held.ends(60));

    // One check passes while the other still fails.
    held.run(("tip", None), "unit:mine", &first, Outcome::Pass, 61);
    held.run(("tip", None), "unit:also", &first, Outcome::Fail, 62);
    assert!(!held.ends(63));

    held.run(("land", None), "unit:also", &second, Outcome::Pass, 64);
    assert!(held.ends(65));
    let text = held.last_comment();
    for part in [
        &held.regression,
        &format!("`unit:mine` passed at {first}"),
        &format!("`unit:also` passed at {second}"),
    ] {
        assert!(text.contains(part.as_str()), "{text}");
    }
    let released = ticket(&held.conn, &held.id);
    assert!(!released.metadata.contains_key(HOLD_CHECKS));
    let blocker = ticket(&held.conn, &held.regression);
    assert_ne!(blocker.status, Status::Closed);
}

#[test]
fn a_pass_that_says_nothing_about_newer_staging_keeps_the_hold() {
    let mut held = Held::new("hold-evidence", &["unit:mine"]);
    let old = held.failed_at.clone();
    let fixed = held.repos.push_commit("src/a.rs", "fix: a check");
    let broken = held.repos.push_commit("src/b.rs", "feat: break it again");
    let worker = file(&mut held.conn, &[("A repair", &[], &[])])[0].to_string();

    // The commit where it failed, a commit that never landed, and a worker's edited tree.
    held.run(("tip", None), "unit:mine", &old, Outcome::Pass, 61);
    let unlanded = "e".repeat(40).parse().unwrap();
    held.run(("land", None), "unit:mine", &unlanded, Outcome::Pass, 62);
    held.run(
        ("test", Some(&worker)),
        "unit:mine",
        &broken,
        Outcome::Pass,
        63,
    );
    assert!(!held.ends(64));

    // It passed once, and fails again at a later commit.
    held.run(("tip", None), "unit:mine", &fixed, Outcome::Pass, 65);
    held.run(("tip", None), "unit:mine", &broken, Outcome::Fail, 66);
    assert!(!held.ends(67));

    // The worker's change lands, rebased, so its pass now describes a commit of `staging`.
    held.run(
        ("test", Some(&worker)),
        "unit:mine",
        &old,
        Outcome::Pass,
        68,
    );
    let landed = held
        .repos
        .push_commit("src/c.rs", "fix: the check for good");
    held.conn
        .execute(
            "UPDATE tickets SET landed_at = ?2, landed = ?3 WHERE id = ?1",
            params![
                worker,
                at(69.0).to_string(),
                json!({"commits": [landed], "files": [], "note": ""}).to_string()
            ],
        )
        .unwrap();
    assert!(held.ends(70));
    assert!(held.last_comment().contains(landed.as_str()));
}

#[test]
fn the_hold_still_ends_when_the_regression_ticket_closes() {
    // With the checks that stopped the landing known, and with none known.
    for (name, refused_for) in [
        ("hold-closes", &["unit:mine"] as &[&str]),
        ("hold-unknown", &[]),
    ] {
        let mut held = Held::new(name, refused_for);
        let before = ticket(&held.conn, &held.id);
        assert_eq!(before.defer_until, Some(at(1.0 + TICKET_HOLD_LASTS_S)));
        assert_eq!(
            before.metadata.contains_key(HOLD_CHECKS),
            !refused_for.is_empty()
        );
        let tip = held.repos.push_commit("src/a.rs", "fix: another check");
        held.run(("tip", None), "unit:other", &tip, Outcome::Pass, 61);
        assert!(!held.ends(62));
        held.conn
            .execute(
                "UPDATE tickets SET status = 'closed' WHERE id = ?1",
                [&held.regression],
            )
            .unwrap();
        assert!(held.ends(63));
        assert!(
            held.last_comment()
                .contains(&format!("{} closed", held.regression))
        );
        assert!(
            !ticket(&held.conn, &held.id)
                .metadata
                .contains_key(HOLD_CHECKS)
        );
    }
}
