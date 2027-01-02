//! A repair ticket that upkeep files at a release train's first failure is offered at once, and
//! one ticket the queue cannot read never stops the queue from offering the others.
//!
//! On December 17 a repair filed while its train was still verifying had no repair deadline,
//! because the train's repair window starts only once the generation has every verdict. Reading
//! the ticket's repair target failed, and that one error failed `/next` for every machine for
//! 42 minutes.

use std::collections::BTreeMap;

use rusqlite::{Connection, TransactionBehavior};
use serde_json::{Value, json};

use ignite_core::config::{Candidate, Os};
use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::fleet::{MachineState, ProviderSample, ProviderSetting};
use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{
    ExclusionConflict, Phase, Pin, Record, Settings, TrainId, VERSION,
};
use ignite_store::hub::{self, train::repairs};

use crate::routes::dispatch::placement_tests::{capacity, record};
use crate::routes::dispatch::queue::held;
use crate::routes::dispatch::speed_tests::fleet;
use crate::routes::dispatch::tests::{
    Parent, at, file, file_under, free, open, post, register, start,
};

/// A hub whose policy sets a 150-minute train deadline and holds repairs for every verdict, with
/// one ordinary ticket ready.
fn hub_with_work() -> (Connection, TicketId) {
    let mut conn = open();
    register(&mut conn);
    publish_policy(&conn);
    let work = file(&mut conn, &[("Feature", &[], &[])]).remove(0);
    (conn, work)
}

/// Makes `jarvis` (`m-1`) the machine that verifies release trains.
fn publish_policy(conn: &Connection) {
    conn.execute(
        "UPDATE machines SET train_version=?1 WHERE id='m-1'",
        [VERSION],
    )
    .unwrap();
    hub::candidate_round::publish(
        conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Macos, "jarvis".into())].into(),
                ..Candidate::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 120,
                switch_off_unattributed: false,
                repair_after_verdicts: true,
                repair_silent_minutes: 0,
                deadline_minutes: 150,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
}

fn pin() -> Pin {
    Pin {
        train: TrainId(1),
        generation: 1,
        head: "bbbb".parse().unwrap(),
    }
}

fn train(pin: Pin, phase: Phase) -> Record {
    Record {
        expected_master: "aaaa".parse().unwrap(),
        cutoff: start(),
        cut: pin.head.clone(),
        pin,
        started_at: start(),
        phase,
        blocked: None,
        verification_blocks: BTreeMap::new(),
        broken_build: None,
        first_failure_at: None,
        defer_at: None,
        escalate_at: at(21600.0),
        exclusion_conflict: None,
        owed: Vec::new(),
        retired: false,
    }
}

/// Train 1, still verifying its first generation, with a repair ticket filed for a failure and
/// no repair window started.
fn early_repair(conn: &mut Connection) -> TicketId {
    let id = file(conn, &[("Repair the release", &[repairs::LABEL], &[])]).remove(0);
    let pin = pin();
    let record = train(pin.clone(), Phase::Verifying);
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    tx.execute(
        "INSERT INTO train_records(id,record_json) VALUES (1,?1)",
        [json!(record).to_string()],
    )
    .unwrap();
    repairs::save(
        &tx,
        pin.train,
        &id,
        &repairs::Repair {
            cause: repairs::Cause::Unattributed,
            landing: None,
            original_authors: BTreeMap::new(),
            evidence: vec![repairs::Sighting {
                pin,
                platform: Os::Macos,
                result: Some(ResultKey {
                    check: "unit:release".parse().unwrap(),
                    hash: "a".repeat(64).parse().unwrap(),
                    platform: Some(Os::Macos),
                }),
                attribution: None,
                infrastructure: None,
                no_verdict: false,
                listing_output: None,
            }],
            staging_since: None,
        },
    )
    .unwrap();
    tx.commit().unwrap();
    id
}

/// The tickets `/next` offers machines `m-1`, `m-2` and `m-3` in turn.
fn offers(conn: &mut Connection) -> Vec<String> {
    ["m-1", "m-2", "m-3"]
        .iter()
        .enumerate()
        .filter_map(|(i, machine)| {
            let session = format!("s-{i}");
            let (status, reply) = post(conn, "/next", &free(machine, &[&session]), at(1.0));
            assert_eq!(status, 200, "{reply}");
            reply["ticket"].as_str().map(str::to_owned)
        })
        .collect()
}

#[test]
fn a_repair_filed_while_the_train_verifies_is_offered_with_the_other_work() {
    let (mut conn, work) = hub_with_work();
    let repair = early_repair(&mut conn);
    // Until the generation has every verdict, the repair is due by the train's deadline.
    let repairs::Target::Active(target) = repairs::target(&conn, &repair).unwrap() else {
        panic!("the early repair is not active");
    };
    assert_eq!(target.defer_at, at(150.0 * 60.0));
    let offered = offers(&mut conn);
    assert!(offered.contains(&repair.to_string()), "{offered:?}");
    assert!(offered.contains(&work.to_string()), "{offered:?}");
}

/// On December 24 each request for work decoded over 100 MB of a train's evidence once for every
/// open repair. The evidence here cannot be decoded at all, and every repair is still offered,
/// because what failed is read from the summary stored beside it.
#[test]
fn offering_several_repairs_never_decodes_the_trains_evidence() {
    let (mut conn, work) = hub_with_work();
    let first = early_repair(&mut conn);
    let second = file(
        &mut conn,
        &[("Repair the release too", &[repairs::LABEL], &[])],
    )
    .remove(0);
    let copied = conn
        .execute(
            "INSERT INTO train_repairs(train, cause, ticket, repair_json)
             SELECT train, 'another', ?1, repair_json FROM train_repairs WHERE ticket = ?2",
            [second.as_str(), first.as_str()],
        )
        .unwrap();
    assert_eq!(copied, 1);
    conn.execute_batch(
        "INSERT INTO train_evidence(train, generation, platform, evidence_json)
         VALUES (1, 1, 'macos', 'not JSON');",
    )
    .unwrap();
    assert!(hub::train::evidence(&conn, &pin()).is_err());
    let mut offered = offers(&mut conn);
    offered.sort();
    let mut expected = [first, second, work].map(|id| id.to_string());
    expected.sort();
    assert_eq!(offered, expected);
}

/// Asks for work for `machine`, which runs Windows if it is `m-3`.
fn ask(conn: &mut Connection, machine: &str, now: Timestamp) -> Value {
    let mut body = free(machine, &["local_a"]);
    if machine == "m-3" {
        body["os"] = json!("windows");
    }
    let (status, reply) = post(conn, "/next", &body, now);
    assert_eq!(status, 200, "{reply}");
    reply
}

/// Release train 33 was verified on one machine and its repair given to another, which had to
/// build and list everything again.
#[test]
fn a_repair_goes_to_the_machine_that_verified_the_train() {
    // The verifier is the slower machine, and still not twice as slow.
    let mut conn = fleet(["0.6", "1.0", "1.0"], at(1.0));
    publish_policy(&conn);
    let repair = early_repair(&mut conn);
    assert_eq!(ask(&mut conn, "m-2", at(1.0)), Value::Null);
    assert_eq!(ask(&mut conn, "m-3", at(2.0)), Value::Null);
    assert_eq!(ask(&mut conn, "m-1", at(3.0))["ticket"], repair.as_str());
}

#[test]
fn a_repair_waits_ten_minutes_for_a_busy_verifier() {
    let mut conn = fleet(["1.0", "1.0", "1.0"], start());
    publish_policy(&conn);
    let repair = early_repair(&mut conn);
    let mut busy = capacity(true);
    busy.worker_room = 0;
    for (now, offered) in [(1.0, false), (590.0, false), (602.0, true)] {
        record(&conn, "m-1", &busy, at(now));
        record(&conn, "m-2", &capacity(true), at(now));
        let reply = ask(&mut conn, "m-2", at(now));
        assert_eq!(
            reply["ticket"] == repair.as_str(),
            offered,
            "{now}: {reply}"
        );
    }
}

#[test]
fn a_repair_does_not_wait_for_a_verifier_that_is_much_slower() {
    let mut conn = fleet(["0.3", "1.0", "1.0"], at(1.0));
    publish_policy(&conn);
    let repair = early_repair(&mut conn);
    assert_eq!(ask(&mut conn, "m-2", at(1.0))["ticket"], repair.as_str());
}

#[test]
fn a_ticket_whose_repair_cannot_be_read_is_left_out_and_the_rest_are_offered() {
    let (mut conn, work) = hub_with_work();
    let repair = early_repair(&mut conn);
    // Valid JSON that is not a repair: the queue's own SQL still reads it, but the ticket's
    // repair target cannot be decoded.
    conn.execute(
        r#"UPDATE train_repairs SET repair_json='{"evidence":[1]}'"#,
        [],
    )
    .unwrap();
    assert!(repairs::target(&conn, &repair).is_err());
    let offered = offers(&mut conn);
    assert_eq!(offered, vec![work.to_string()]);
}

/// Train 1 in `phase`, with the ticket that adapts one of its repairs to `staging`. The repair
/// was written with Claude on multivac (`m-2`).
fn adaptation(conn: &mut Connection, phase: Phase) -> TicketId {
    let id = file(conn, &[("Adapt the repair", &["train-adaptation"], &[])]).remove(0);
    conn.execute(
        "INSERT INTO train_records(id,record_json) VALUES (1,?1)",
        [json!(train(pin(), phase)).to_string()],
    )
    .unwrap();
    let metadata = json!({
        "train_adaptation": {"ticket": "T1", "train": TrainId(1)},
        "culprit_affinity": {
            "landing": {"machine": "m-2", "provider": "claude"},
            "machine_label": "machine:multivac",
            "added_label": false,
        },
    });
    conn.execute(
        "UPDATE tickets SET metadata = ?2 WHERE id = ?1",
        [id.as_str(), &metadata.to_string()],
    )
    .unwrap();
    id
}

/// The adaptation of train 34 waited 44 minutes for the slowest machine, which wrote the repair
/// and was full.
#[test]
fn an_adaptation_goes_to_the_fastest_machine_with_room_when_its_authors_is_full() {
    // With room, multivac is fast enough to keep the ticket.
    for (author_full, taker) in [(false, "m-2"), (true, "m-3")] {
        let mut conn = fleet(["0.5", "0.8", "1.0"], start());
        let mut author = capacity(true);
        if author_full {
            author.worker_room = 0;
        }
        record(&conn, "m-2", &author, at(1.0));
        let id = adaptation(&mut conn, Phase::Reconciling);
        assert_eq!(ask(&mut conn, "m-1", at(1.0)), Value::Null);
        let reply = ask(&mut conn, taker, at(2.0));
        assert_eq!(reply["ticket"], id.as_str(), "{reply}");
        assert_eq!(reply["master_blocker"], true, "{reply}");
    }
}

#[test]
fn an_adaptation_holds_master_back_only_until_its_train_is_complete() {
    for (phase, holds) in [
        (Phase::Promoting, true),
        (Phase::Reconciling, true),
        (Phase::Complete, false),
    ] {
        let mut conn = open();
        let id = adaptation(&mut conn, phase);
        assert_eq!(
            held::holds_master_id(&conn, id.as_str()).unwrap(),
            holds,
            "{phase:?}"
        );
    }
}

/// The train completed without the adaptation, so the next train cannot ship until it lands.
#[test]
fn an_adaptation_left_to_the_next_train_still_holds_master_back() {
    let mut conn = open();
    let id = adaptation(&mut conn, Phase::Complete);
    let holds = |conn: &Connection| held::holds_master_id(conn, id.as_str()).unwrap();
    assert!(!holds(&conn));
    conn.execute(
        "INSERT INTO train_dispositions(train,source,excluded,disposition_json)
         VALUES (1,'eeee',0,?1)",
        [json!({"staging": {"adaptation": id.as_str()}}).to_string()],
    )
    .unwrap();
    assert!(holds(&conn));
    conn.execute(
        "UPDATE train_dispositions SET disposition_json=?1",
        [json!({"staging": {"applied": "ffff"}}).to_string()],
    )
    .unwrap();
    assert!(!holds(&conn));
}

/// Makes `owner` the ticket that verifying train 1 waits for to resolve a conflicting exclusion.
pub(in crate::routes::dispatch) fn exclusion_conflict(conn: &Connection, owner: &TicketId) {
    let mut record = train(pin(), Phase::Verifying);
    record.exclusion_conflict = Some(ExclusionConflict {
        source: "cccc".parse().unwrap(),
        head: record.pin.head.clone(),
        owner: owner.clone(),
        reason: "later work changed the same lines".to_owned(),
        recheck: None,
    });
    conn.execute(
        "INSERT INTO train_records(id,record_json) VALUES (1,?1)",
        [json!(record).to_string()],
    )
    .unwrap();
}

/// An epic with `max_workers`, its two tickets of allocation 50, and a loose ticket of
/// allocation 1000. A train waits for the epic's second ticket.
fn conflict_in_epic(max_workers: u32) -> (Connection, [TicketId; 3]) {
    let mut conn = open();
    register(&mut conn);
    let (epic, children) = file_under(
        &mut conn,
        Parent::Epic(Some(1)),
        &[("Sibling", &[], &[]), ("Owner", &[], &[])],
    );
    let (_, mut loose) = file_under(&mut conn, Parent::Loose, &[("Urgent", &[], &[])]);
    let urgent = loose.remove(0);
    let [sibling, owner] = <[TicketId; 2]>::try_from(children).unwrap();
    for (id, allocation) in [(&sibling, 50), (&owner, 50), (&urgent, 1000)] {
        conn.execute(
            "UPDATE tickets SET allocation = ?2 WHERE id = ?1",
            rusqlite::params![id.as_str(), allocation],
        )
        .unwrap();
    }
    conn.execute(
        "UPDATE tickets SET max_workers = ?2 WHERE id = ?1",
        rusqlite::params![epic.unwrap().as_str(), max_workers],
    )
    .unwrap();
    exclusion_conflict(&conn, &owner);
    (conn, [sibling, owner, urgent])
}

/// Asks for `m-1` with `slots_free` of its two build slots free and its one build ticket allowed
/// by the build limit already held by `holder`.
fn ask_at_limit(conn: &mut Connection, holder: &TicketId, slots_free: u32) -> Value {
    let mut body = free("m-1", &["local_a"]);
    body["admit_cores"] = json!(2.2);
    body["pressure"] = json!(DispatchPressure {
        build_slots: 2,
        build_slots_free: slots_free,
        slot_holders: [holder.clone()].into_iter().collect(),
        ..DispatchPressure::default()
    });
    let (status, reply) = post(conn, "/next", &body, at(1.0));
    assert_eq!(status, 200, "{reply}");
    reply
}

/// Release train 55 was held for 20 minutes by a conflicting exclusion whose owner, a child of an
/// epic, waited in its epic's place in the queue.
#[test]
fn the_owner_of_a_conflicting_exclusion_goes_first_until_it_is_resolved() {
    let (mut conn, [_, owner, _]) = conflict_in_epic(2);
    assert_eq!(ask(&mut conn, "m-1", at(1.0))["ticket"], owner.as_str());

    let (mut conn, [_, owner, urgent]) = conflict_in_epic(2);
    conn.execute(
        "UPDATE train_records SET record_json = json_remove(record_json, '$.exclusion_conflict')",
        [],
    )
    .unwrap();
    assert_eq!(ask(&mut conn, "m-1", at(1.0))["ticket"], urgent.as_str());
    let allocation: u32 = conn
        .query_row(
            "SELECT allocation FROM tickets WHERE id = ?1",
            [owner.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(allocation, 50);
}

#[test]
fn an_exclusion_owner_starts_over_the_build_limit_but_never_on_an_occupied_slot() {
    for (slots_free, starts) in [(1, true), (0, false)] {
        let (mut conn, [sibling, owner, _]) = conflict_in_epic(2);
        let claim = crate::routes::dispatch::tests::claim(sibling.as_str(), "local_holder");
        assert_eq!(post(&mut conn, "/claims", &claim, start()).0, 200);
        let reply = ask_at_limit(&mut conn, &sibling, slots_free);
        assert_eq!(reply["ticket"] == owner.as_str(), starts, "{reply}");
        assert_eq!(reply["ticket"].is_null(), !starts, "{reply}");
    }
}

/// The write refuses a ticket of an epic at its cap, so choosing the owner would have kept every
/// other ticket from the machine.
#[test]
fn an_exclusion_owner_in_an_epic_at_its_cap_waits_and_other_work_starts() {
    let (mut conn, [sibling, _, urgent]) = conflict_in_epic(1);
    let claim = crate::routes::dispatch::tests::claim(sibling.as_str(), "local_holder");
    assert_eq!(post(&mut conn, "/claims", &claim, start()).0, 200);
    assert_eq!(ask(&mut conn, "m-1", at(1.0))["ticket"], urgent.as_str());
}

fn enable_providers(conn: &mut Connection, names: &[&str]) {
    let mut settings = hub::fleet_settings::settings(conn).unwrap();
    let version = settings.version;
    for name in names {
        settings.providers.insert(
            (*name).to_owned(),
            ProviderSetting {
                enabled: true,
                share: 50,
                stop_percent: 99,
                ..ProviderSetting::default()
            },
        );
    }
    hub::fleet_settings::put(conn, version, settings, "operator", start()).unwrap();
}

fn hold_provider(conn: &Connection, provider: &str) {
    hub::provider_usage::record(
        conn,
        &ProviderSample {
            provider: provider.to_owned(),
            at: start(),
            machine: "m-1".parse().unwrap(),
            status: "ok".into(),
            label: Some("weekly".into()),
            percent_used: Some(99.0),
            resets_at: Some(at(86_400.0).to_string()),
            note: None,
        },
    )
    .unwrap();
}

fn ask_room(
    conn: &mut Connection,
    machine: &str,
    os: Os,
    providers: &[&str],
    now: Timestamp,
) -> Value {
    let mut body = free(machine, &[]);
    body.as_object_mut().unwrap().remove("idle_workers");
    body["os"] = json!(os);
    body["room"] = json!({
        "start": 2,
        "providers": providers.iter().map(|name| json!({
            "name": name,
            "tiers": ["high", "light", "opus", "sonnet"]
        })).collect::<Vec<_>>()
    });
    let (status, reply) = post(conn, "/next", &body, now);
    assert_eq!(status, 200, "{reply}");
    reply
}

#[test]
fn an_exclusion_owner_bypasses_unservable_inherited_provider_and_machine_pins() {
    let mut conn = open();
    register(&mut conn);
    enable_providers(&mut conn, &["claude", "codex"]);
    hold_provider(&conn, "codex");

    let (epic, children) = file_under(
        &mut conn,
        Parent::Epic(Some(2)),
        &[("Sibling", &[], &[]), ("Owner", &[], &[])],
    );
    let [_, owner] = <[TicketId; 2]>::try_from(children).unwrap();
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![
            epic.unwrap().as_str(),
            json!(["provider:codex", "machine:cloud"]).to_string()
        ],
    )
    .unwrap();
    exclusion_conflict(&conn, &owner);

    let reply = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(1.0));
    assert_eq!(reply["ticket"], owner.as_str(), "{reply}");
    assert_eq!(reply["provider"], "claude", "{reply}");

    // Without the active exclusion conflict, inherited epic pins still block local claude.
    conn.execute(
        "UPDATE train_records SET record_json = json_remove(record_json, '$.exclusion_conflict')",
        [],
    )
    .unwrap();
    let blocked = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(2.0));
    assert!(blocked["ticket"].is_null(), "{blocked}");
}

#[test]
fn an_exclusion_owner_keeps_inherited_pins_when_an_active_unheld_worker_matches() {
    let mut conn = open();
    register(&mut conn);
    let second = json!({
        "machine": "m-2",
        "name": "multivac",
        "os": "macos",
        "cores": 18,
        "memory_mb": 65536,
        "families": [],
        "version": "d97ed0e"
    });
    assert_eq!(
        post(&mut conn, "/machines/register", &second, start()).0,
        200
    );
    let beat = json!({
        "machine": "m-2",
        "version": "d97ed0e",
        "workers": [],
        "cli_apps": ["codex"]
    });
    assert_eq!(
        post(&mut conn, "/machines/heartbeat", &beat, start()).0,
        200
    );
    enable_providers(&mut conn, &["claude", "codex"]);

    let (epic, children) = file_under(&mut conn, Parent::Epic(Some(2)), &[("Owner", &[], &[])]);
    let owner = children.into_iter().next().unwrap();
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![
            epic.unwrap().as_str(),
            json!(["provider:codex"]).to_string()
        ],
    )
    .unwrap();
    exclusion_conflict(&conn, &owner);

    // Active unheld `m-2` offers `codex`, so `m-1` offering only `claude` does not bypass the pin.
    let skipped = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(1.0));
    assert!(skipped["ticket"].is_null(), "{skipped}");

    // Once `codex` is held, no active unheld worker matches, so `m-1` claims it on `claude`.
    hold_provider(&conn, "codex");
    let rescued = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(2.0));
    assert_eq!(rescued["ticket"], owner.as_str(), "{rescued}");
    assert_eq!(rescued["provider"], "claude", "{rescued}");
}

#[test]
fn an_exclusion_owner_preserves_explicit_needs_os() {
    let mut conn = open();
    for (id, name, os) in [("m-1", "linux-host", "linux"), ("m-2", "mac-host", "macos")] {
        let machine = json!({
            "machine": id,
            "name": name,
            "os": os,
            "cores": 18,
            "memory_mb": 65536,
            "families": [],
            "version": "d97ed0e"
        });
        assert_eq!(
            post(&mut conn, "/machines/register", &machine, start()).0,
            200
        );
    }
    enable_providers(&mut conn, &["claude", "codex"]);
    hold_provider(&conn, "codex");

    let (epic, children) = file_under(&mut conn, Parent::Epic(Some(2)), &[("Owner", &[], &[])]);
    let owner = children.into_iter().next().unwrap();
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![
            epic.unwrap().as_str(),
            json!(["provider:codex", "machine:cloud"]).to_string()
        ],
    )
    .unwrap();
    conn.execute(
        "UPDATE tickets SET needs_os = 'macos' WHERE id = ?1",
        [owner.as_str()],
    )
    .unwrap();
    exclusion_conflict(&conn, &owner);

    let wrong_os = ask_room(&mut conn, "m-1", Os::Linux, &["claude"], at(1.0));
    assert!(wrong_os["ticket"].is_null(), "{wrong_os}");
    let right_os = ask_room(&mut conn, "m-2", Os::Macos, &["claude"], at(2.0));
    assert_eq!(right_os["ticket"], owner.as_str(), "{right_os}");
    assert_eq!(right_os["provider"], "claude", "{right_os}");
}

#[test]
fn an_exclusion_owner_preserves_ticket_level_pins() {
    // A ticket-level machine pin stays intact even when that machine is off.
    let mut conn = open();
    register(&mut conn);
    let cygnus = json!({
        "machine": "m-2",
        "name": "cygnus",
        "os": "macos",
        "cores": 18,
        "memory_mb": 65536,
        "families": [],
        "version": "d97ed0e"
    });
    assert_eq!(
        post(&mut conn, "/machines/register", &cygnus, start()).0,
        200
    );
    enable_providers(&mut conn, &["claude", "codex"]);
    hold_provider(&conn, "codex");
    hub::fleet_settings::set_machine_state(
        &mut conn,
        "cygnus",
        MachineState::Off,
        "operator",
        start(),
    )
    .unwrap();

    let (epic, children) = file_under(
        &mut conn,
        Parent::Epic(Some(2)),
        &[("Owner", &["machine:cygnus"], &[])],
    );
    let owner = children.into_iter().next().unwrap();
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![
            epic.unwrap().as_str(),
            json!(["provider:codex"]).to_string()
        ],
    )
    .unwrap();
    exclusion_conflict(&conn, &owner);

    let wrong_machine = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(1.0));
    assert!(wrong_machine["ticket"].is_null(), "{wrong_machine}");

    // A ticket-level provider pin stays intact even when that provider is held.
    let mut conn = open();
    register(&mut conn);
    enable_providers(&mut conn, &["claude", "codex"]);
    hold_provider(&conn, "codex");

    let (epic, children) = file_under(
        &mut conn,
        Parent::Epic(Some(2)),
        &[("Owner", &["provider:codex"], &[])],
    );
    let owner = children.into_iter().next().unwrap();
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![epic.unwrap().as_str(), json!(["machine:cloud"]).to_string()],
    )
    .unwrap();
    exclusion_conflict(&conn, &owner);

    let wrong_provider = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(1.0));
    assert!(wrong_provider["ticket"].is_null(), "{wrong_provider}");
}

#[test]
fn the_release_train_bypass_drops_an_inherited_pin_but_not_a_reservation() {
    let mut conn = open();
    register(&mut conn);
    enable_providers(&mut conn, &["claude", "codex"]);
    let mut settings = hub::fleet_settings::settings(&conn).unwrap();
    settings.reserve("claude", "sprint:proven");
    hub::fleet_settings::put(&mut conn, settings.version, settings, "operator", start()).unwrap();
    let (epic, children) = file_under(&mut conn, Parent::Epic(Some(2)), &[("Owner", &[], &[])]);
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![
            epic.unwrap().as_str(),
            json!(["provider:gemini"]).to_string()
        ],
    )
    .unwrap();
    exclusion_conflict(&conn, &children[0]);

    let reserved = ask_room(&mut conn, "m-1", Os::Macos, &["claude"], at(1.0));
    assert!(reserved["ticket"].is_null(), "{reserved}");
    let codex = ask_room(&mut conn, "m-1", Os::Macos, &["codex"], at(2.0));
    assert_eq!(codex["ticket"], children[0].as_str(), "{codex}");
}
