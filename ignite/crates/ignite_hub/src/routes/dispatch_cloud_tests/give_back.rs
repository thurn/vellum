use super::*;
use ignite_core::protocol::cloud::CloudProvider;

use crate::routes::dispatch::{CloudWorker, claim_for_cloud, cloud_status, release_for_cloud};
use crate::upkeep::stuck::release_held;

mod worker_comments;

/// Puts `ticket` in progress for the cloud session `session`, as its claim does, and gives the
/// session a work token, marked as having pushed a bundle when `pushed`.
fn claimed_by(conn: &mut Connection, ticket: &TicketId, session: &str, pushed: bool) {
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', assignee = ?2,
                session = ?2, machine = ?3, claimed_at = ?4 WHERE id = ?1",
        rusqlite::params![
            ticket.as_str(),
            session,
            format!("cloud-{session}"),
            start().to_string()
        ],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO cloud_tokens (hash, scope, ticket, session, created_at, expires_at, used_at)
         VALUES ('work-hash', 'work', ?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            ticket.as_str(),
            session,
            start().to_string(),
            at(86_400.0).to_string(),
            pushed.then(|| at(0.5).to_string())
        ],
    )
    .unwrap();
}

/// What the ticket records as its saved work, and the text of its last comment.
fn saved_and_note(conn: &Connection, ticket: &TicketId) -> (Option<Value>, String) {
    let loaded = hub::tickets::load(conn, ticket.as_str()).unwrap().unwrap();
    let comments = hub::tickets::comments(conn, ticket.as_str()).unwrap();
    (
        loaded.metadata.get("saved_branch").cloned(),
        comments.last().map_or_default(|c| c.text.clone()),
    )
}

/// A silent session that sent its committed work to the hub before it went silent is given
/// back with that work recorded as the ticket's saved work, and the note says where it is.
#[test]
fn a_give_back_names_the_work_a_silent_session_saved() {
    let mut conn = hub_with_cloud();
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    claimed_by(&mut conn, &engine, session, true);
    let saved = format!("refs/ignite/tickets/{engine}");
    let release = json!({"ticket": engine, "session": session,
                         "reason": "silent for 60 minutes.", "saved": saved});
    let path = "/cloud/sessions/release";
    let (status, reply) = launcher_call(&mut conn, "m-1", "POST", path, &release, at(1.0));
    assert_eq!(
        (status, &reply),
        (200, &json!({"released": true})),
        "{reply}"
    );
    let (recorded, note) = saved_and_note(&conn, &engine);
    assert_eq!(recorded, Some(json!(saved)));
    assert!(
        note.starts_with("Released: silent for 60 minutes. "),
        "{note}"
    );
    assert!(note.contains(&saved), "{note}");
    assert!(note.contains(&at(0.5).to_string()), "{note}");
    assert!(note.contains("`ignite start` resumes"), "{note}");
}

/// A session that never sent a bundle leaves no saved work, whatever ref the launcher names.
#[test]
fn a_give_back_of_a_session_that_saved_nothing_records_no_saved_work() {
    let mut conn = hub_with_cloud();
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    claimed_by(&mut conn, &engine, session, false);
    let saved = format!("refs/ignite/tickets/{engine}");
    let release = json!({"ticket": engine, "session": session, "reason": "stalled",
                         "saved": saved});
    let path = "/cloud/sessions/release";
    let (status, reply) = launcher_call(&mut conn, "m-1", "POST", path, &release, at(1.0));
    assert_eq!(status, 200, "{reply}");
    let (recorded, note) = saved_and_note(&conn, &engine);
    assert_eq!(recorded, None);
    assert_eq!(note, "Released: stalled");
}

/// The launcher reads a claimed session's last progress report from its own work token: a
/// report on another session's token for the same ticket is not this session's activity.
#[test]
fn an_open_session_shows_the_progress_reported_with_its_own_work_token() {
    let mut conn = hub_with_cloud();
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    claimed_by(&mut conn, &engine, session, false);
    let shown = |conn: &Connection| {
        crate::routes::dispatch::machines::cloud::open_sessions(conn, at(2.0))
            .unwrap()
            .into_iter()
            .find(|open| open.ticket == engine)
            .and_then(|open| open.last_progress)
    };
    assert_eq!(shown(&conn), None);
    conn.execute(
        "INSERT INTO cloud_tokens (hash, scope, ticket, session, created_at, expires_at,
                                   progress_at, progress_verb)
         VALUES ('other-hash', 'work', ?1, 'cse_99AbCdEfGhIjKlMnOpQrStUv', ?2, ?3, ?4, 'land')",
        rusqlite::params![
            engine.as_str(),
            start().to_string(),
            at(86_400.0).to_string(),
            at(1.5).to_string()
        ],
    )
    .unwrap();
    assert_eq!(shown(&conn), None);
    conn.execute(
        "UPDATE cloud_tokens SET progress_at = ?1, progress_verb = 'checkout-build', executable_commit='abcdef12'
          WHERE hash = 'work-hash'",
        [at(1.0).to_string()],
    )
    .unwrap();
    assert_eq!(shown(&conn), Some(at(1.0)));
    let sessions = crate::routes::dispatch::machines::cloud::open_sessions(&conn, at(2.0)).unwrap();
    let session = sessions.iter().find(|open| open.ticket == engine).unwrap();
    assert!(session.session.is_none());
    assert_eq!(session.progress_verb.as_deref(), Some("checkout-build"));
    assert_eq!(
        session.executable_commit.as_ref().unwrap().as_str(),
        "abcdef12"
    );
}

/// A landings freeze declared at `at(0.0)` on a ticket other than the one under test.
fn landings_freeze(conn: &Connection) -> ignite_core::protocol::emergency::Emergency {
    use ignite_core::protocol::emergency::{Emergency, EmergencyScope};
    let freeze = Emergency {
        ticket: TicketId::new("J9FRZ").unwrap(),
        session: "ignite-upkeep".parse().unwrap(),
        machine: "hub".parse().unwrap(),
        declared_at: at(0.0),
        renewed_at: at(0.0),
        scope: EmergencyScope::Landings,
        allowed: Vec::new(),
        until_master_holds: None,
    };
    hub::emergency::impose(conn, &freeze).unwrap();
    freeze
}

/// A cloud session releases its ticket as `ignite release` does, with the saved branch of its
/// bundle, and the hub's answer is returned.
fn cloud_release(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &str,
    cause: ignite_core::protocol::hub::ReleaseCause,
    hold: Option<ignite_core::protocol::hub::ReleaseHold>,
) -> u16 {
    let worker = CloudWorker {
        ticket: ticket.clone(),
        machine: format!("cloud-{session}").parse().unwrap(),
        session: session.parse().unwrap(),
    };
    let saved = Some(format!("refs/ignite/tickets/{ticket}"));
    let given = ignite_core::protocol::cloud::CloudRelease {
        reason: "Held until the freeze ends.".to_owned(),
        needs: None,
        files: Vec::new(),
        cause,
        hold,
        restoration_refused: false,
        incompatible: None,
    };
    let reply = release_for_cloud(conn, &worker, given, saved, at(1.0));
    reply.status
}

/// Whether cloud dispatch lists the ticket as ready at `now`.
fn cloud_ready(conn: &Connection, ticket: &TicketId, now: Timestamp) -> bool {
    super::super::queue::ready_for_cloud(conn, crate::routes::dispatch::CLOUD_MACHINE, now)
        .unwrap()
        .iter()
        .any(|ready| &ready.id == ticket)
}

/// Several cloud sessions released one ticket after `ignite land` was refused by a landings
/// freeze, and the hub counted two of those releases as give-ups. A release that says the
/// freeze caused it is not counted, and the ticket is not offered to cloud dispatch while the
/// freeze refuses its landing.
#[test]
fn a_cloud_release_after_a_freeze_refusal_is_not_counted_and_waits_for_the_freeze() {
    use ignite_core::protocol::hub::ReleaseCause;
    let mut conn = hub_with_cloud();
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    landings_freeze(&conn);
    for n in 0..3 {
        let session = format!("cse_0{n}AbCdEfGhIjKlMnOpQrStUv");
        conn.execute("DELETE FROM cloud_tokens", []).unwrap();
        claimed_by(&mut conn, &engine, &session, true);
        let status = cloud_release(
            &mut conn,
            &engine,
            &session,
            ReleaseCause::LandingFreeze,
            None,
        );
        assert_eq!(status, 200);
        let loaded = hub::tickets::load(&conn, engine.as_str()).unwrap().unwrap();
        assert_eq!(
            loaded.metadata.get("landing_retry"),
            Some(&Value::Bool(true))
        );
        assert!(!cloud_ready(&conn, &engine, at(2.0)));
    }
    assert!(
        hub::tickets::comments(&conn, engine.as_str())
            .unwrap()
            .iter()
            .all(|comment| !comment.text.contains("held back")),
        "a freeze refusal was counted"
    );
    hub::emergency::clear(&conn).unwrap();
    assert!(cloud_ready(&conn, &engine, at(3.0)));
}

/// `ignite release --hold-until freeze` in a cloud session reaches the hub, which defers the
/// ticket until the freeze ends. Before, the cloud CLI dropped the hold.
#[test]
fn a_cloud_hold_until_the_freeze_defers_the_ticket() {
    use ignite_core::protocol::hub::{ReleaseCause, ReleaseHold};
    let mut conn = hub_with_cloud();
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let freeze = landings_freeze(&conn);
    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    claimed_by(&mut conn, &engine, session, true);
    let hold = Some(ReleaseHold::Freeze);
    assert_eq!(
        cloud_release(&mut conn, &engine, session, ReleaseCause::GaveUp, hold),
        200
    );
    let loaded = hub::tickets::load(&conn, engine.as_str()).unwrap().unwrap();
    assert_eq!(loaded.defer_until, Some(freeze.expires_at()));
}

/// A cloud session told to release after a freeze refused its landing sends both the freeze
/// cause and `--hold-until freeze`. No cloud session is offered the ticket while the freeze is
/// in force, and once it ends and the hold is lifted, cloud dispatch offers it again.
#[test]
fn a_cloud_release_held_for_a_refused_landing_returns_when_the_freeze_ends() {
    use ignite_core::protocol::hub::{ReleaseCause, ReleaseHold};
    let mut conn = hub_with_cloud();
    let engine = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    landings_freeze(&conn);
    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    claimed_by(&mut conn, &engine, session, true);
    let status = cloud_release(
        &mut conn,
        &engine,
        session,
        ReleaseCause::LandingFreeze,
        Some(ReleaseHold::Freeze),
    );
    assert_eq!(status, 200);
    assert!(!cloud_ready(&conn, &engine, at(2.0)));

    hub::emergency::clear(&conn).unwrap();
    crate::upkeep::freeze_holds::sync(&mut conn, at(3.0)).unwrap();
    assert!(cloud_ready(&conn, &engine, at(3.0)));
}

/// The cloud CLI's release carries its cause and hold to the hub in the request body.
#[test]
fn a_cloud_release_body_carries_the_cause_and_hold() {
    use ignite_core::protocol::cloud::CloudRelease;
    use ignite_core::protocol::hub::{ReleaseCause, ReleaseHold};
    let release = CloudRelease {
        reason: "r".to_owned(),
        needs: None,
        files: Vec::new(),
        cause: ReleaseCause::LandingFreeze,
        hold: Some(ReleaseHold::Freeze),
        restoration_refused: true,
        incompatible: None,
    };
    let text = serde_json::to_string(&release).unwrap();
    assert_eq!(
        serde_json::from_str::<CloudRelease>(&text).unwrap(),
        release
    );
    let older: CloudRelease = serde_json::from_str(r#"{"reason": "r"}"#).unwrap();
    assert_eq!((older.cause, older.hold), (ReleaseCause::GaveUp, None));
}

/// Launches a session for the cloud's next ticket at `now`, as the launcher does, and returns the
/// ticket and its code.
fn launched(conn: &mut Connection, session: &str, now: Timestamp) -> (TicketId, String) {
    let reservation = ask(conn, "m-1", true, now);
    let ticket: TicketId = reservation["ticket"].as_str().unwrap().parse().unwrap();
    let request = json!({"ticket": ticket, "reservation": reservation["code"]});
    let (status, launch) = launcher_call(conn, "m-1", "POST", "/cloud/launches", &request, now);
    assert_eq!(status, 200, "{launch}");
    let id: ignite_core::ids::CloudSessionId = session.parse().unwrap();
    assert!(hub::cloud_tokens::register_session(conn, &ticket, &id, now).unwrap());
    assert!(
        crate::routes::dispatch::cloud_work::claim_at_launch(conn, &ticket, &id, now)
            .is_ok_and(|claimed| claimed)
    );
    (ticket, launch["code"].as_str().unwrap().to_owned())
}

const LAUNCHED: &str = "cse_01AbCdEfGhIjKlMnOpQrStUv";

fn codex_launch(conn: &mut Connection) -> (TicketId, String, Timestamp) {
    add_codex(conn, ignite_core::config::CODEX_CLIENT_VERSION);
    set_cloud_policy(conn, false, 0, 1);
    let id = ticket(conn, "engine work", &[], "engine/src/rules.rs");
    let reservation = ask_offering(conn, &["codex"], at(1.0));
    let launch = json!({"ticket": id, "reservation": reservation["code"],
                        "provider": "codex", "session": THREAD});
    let (status, minted) = private_call(conn, "/cloud/launches", &launch, at(2.0));
    assert_eq!(status, 200, "{minted}");
    let register = json!({"ticket": id, "session": THREAD, "tier": "default",
                          "routine": "asenvcfg_saved", "started_at": at(8.0)});
    let (status, reply) = private_call(conn, "/cloud/sessions", &register, at(8.0));
    assert_eq!(status, 200, "{reply}");
    assert_eq!(reply["accepted"], true);

    let expires = serde_json::from_value(minted["code_expires_at"].clone()).unwrap();
    (id, minted["code"].as_str().unwrap().to_owned(), expires)
}

/// The launcher never reports back after registering the thread. The hub must end the
/// claim when the code expires, even though the reservation is already gone.
#[test]
fn upkeep_releases_a_codex_thread_that_never_trades_its_code() {
    let mut conn = hub_with_cloud();
    let (id, _, expires) = codex_launch(&mut conn);
    let before = expires.plus_seconds(-1.0);
    let counts = |conn: &Connection, now| {
        cloud_status(conn, now)
            .unwrap()
            .unwrap()
            .counts(CloudProvider::Codex)
    };
    assert!(release_held(&mut conn, before).unwrap().is_empty());
    assert_eq!(counts(&conn, before), (0, 1));
    assert_eq!(release_held(&mut conn, expires).unwrap(), [id.as_str()]);
    assert_eq!(counts(&conn, expires), (0, 0));
    assert!(release_held(&mut conn, expires).unwrap().is_empty());
    assert!(saved_and_note(&conn, &id).1.contains("expired"));
    let local = ask(&mut conn, "m-1", false, expires.plus_seconds(1.0));
    assert_eq!(local["ticket"], id.as_str(), "{local}");
}

#[test]
fn upkeep_keeps_a_codex_thread_that_connected_just_before_expiry() {
    let mut conn = hub_with_cloud();
    let (_, code, expires) = codex_launch(&mut conn);
    let tokens = hub::cloud_tokens::exchange(&mut conn, &code, expires.plus_seconds(-1.0))
        .unwrap()
        .unwrap();
    // A build can keep the worker from reporting its checkout for several minutes.
    let later = expires.plus_seconds(600.0);
    assert!(release_held(&mut conn, later).unwrap().is_empty());
    let status = cloud_status(&conn, later).unwrap().unwrap();
    assert_eq!(status.counts(CloudProvider::Codex), (1, 0));
    assert!(
        hub::cloud_tokens::verify(&conn, &tokens.work_token, later)
            .unwrap()
            .is_some()
    );
}

/// A ticket whose cloud session never started goes to a local worker next, and the cloud is
/// offered it again only if no local worker takes it for two hours.
#[test]
fn a_ticket_whose_launch_never_started_goes_to_a_local_worker_next() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    let filed = self::ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    // An earlier worker's tree is still on the reopened ticket. It does not make the new
    // session look started.
    conn.execute(
        "UPDATE tickets SET tree = 'tree-03' WHERE id = ?1",
        [filed.as_str()],
    )
    .unwrap();
    let (engine, _) = launched(&mut conn, LAUNCHED, at(1.0));
    assert_eq!(engine, filed);
    let status = cloud_status(&conn, at(2.0)).unwrap().unwrap();
    assert_eq!(status.counts(CloudProvider::Claude), (0, 1), "{status:?}");

    let release = json!({"ticket": engine, "session": LAUNCHED, "reason": "no container",
                         "reservation_only": true});
    let path = "/cloud/sessions/release";
    let (_, reply) = launcher_call(&mut conn, "m-1", "POST", path, &release, at(700.0));
    assert_eq!(reply, json!({"released": true}));

    let reply = ask(&mut conn, "m-1", true, at(701.0));
    assert!(reply["ticket"].is_null(), "{reply}");
    let later = at(700.0 + 2.0 * 3600.0 + 1.0);
    let ready = crate::routes::dispatch::queue::ready_one(&conn, &engine, "cloud", later)
        .unwrap()
        .unwrap();
    let kept = |now| {
        crate::routes::dispatch::machines::cloud::local_first(&conn, &ready, now)
            .unwrap()
            .is_some()
    };
    assert!(kept(at(701.0)) && !kept(later));
    let reply = ask(&mut conn, "m-1", false, at(702.0));
    assert_eq!(reply["ticket"], engine.as_str(), "{reply}");
}

/// A session that traded its code is working, though its `ignite start` still builds, so the
/// launcher cannot give its ticket back as one that never started.
#[test]
fn a_session_that_traded_its_code_is_working_and_keeps_its_ticket() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    self::ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let (engine, code) = launched(&mut conn, LAUNCHED, at(1.0));
    assert!(
        hub::cloud_tokens::exchange(&mut conn, &code, at(30.0))
            .unwrap()
            .is_some()
    );
    let status = cloud_status(&conn, at(31.0)).unwrap().unwrap();
    assert_eq!(status.counts(CloudProvider::Claude), (1, 0), "{status:?}");
    assert_eq!(status.sessions[0].contacted_at, Some(at(30.0)));
    assert_eq!(status.sessions[0].session, None);
    let release = json!({"ticket": engine, "session": LAUNCHED, "reason": "no container",
                         "reservation_only": true});
    let path = "/cloud/sessions/release";
    let (_, reply) = launcher_call(&mut conn, "m-1", "POST", path, &release, at(700.0));
    assert_eq!(reply, json!({"released": false}));
}

#[test]
fn a_timeout_cannot_take_back_a_worker_that_reported_after_the_status_read() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    let (id, code) = launched(&mut conn, LAUNCHED, at(1.0));
    let status = |conn: &Connection, now| {
        let mut open = cloud_status(conn, now).unwrap().unwrap();
        assert_eq!(open.sessions.len(), 1);
        open.sessions.pop().unwrap()
    };
    let timeout =
        |conn: &mut Connection, observed: &ignite_core::protocol::cloud::OpenCloudSession, now| {
            let request = json!({"ticket": id, "session": LAUNCHED, "observed": observed,
                             "reason": "silent after a wake"});
            let (code, reply) = private_call(conn, "/cloud/sessions/release", &request, now);
            assert_eq!(code, 200, "{reply}");
            reply["released"].as_bool().unwrap()
        };

    let launching = status(&conn, at(2.0));
    let tokens = hub::cloud_tokens::exchange(&mut conn, &code, at(30.0))
        .unwrap()
        .unwrap();
    assert!(!timeout(&mut conn, &launching, at(31.0)));
    let grant = hub::cloud_tokens::verify(&conn, &tokens.work_token, at(32.0))
        .unwrap()
        .unwrap();
    let starting = status(&conn, at(33.0));
    assert!(hub::cloud_tokens::record_progress(&conn, &grant, "start", None, at(34.0)).unwrap());
    assert!(!timeout(&mut conn, &starting, at(35.0)));

    let worker = CloudWorker {
        ticket: id.clone(),
        machine: format!("cloud-{LAUNCHED}").parse().unwrap(),
        session: LAUNCHED.parse().unwrap(),
    };
    let claimed = crate::routes::dispatch::claim_for_cloud(
        &mut conn,
        &worker,
        "checkout".parse().unwrap(),
        at(36.0),
    );
    assert_eq!(claimed.status, 200);
    conn.execute_batch("PRAGMA query_only = ON").unwrap();
    assert!(hub::cloud_tokens::record_progress(&conn, &grant, "run", None, at(3639.0)).is_err());
    let silent = status(&conn, at(3640.0));
    assert_eq!(silent.last_progress, Some(at(34.0)));
    conn.execute_batch("PRAGMA query_only = OFF").unwrap();
    assert!(hub::cloud_tokens::record_progress(&conn, &grant, "run", None, at(3641.0)).unwrap());
    assert!(!timeout(&mut conn, &silent, at(3642.0)));
    let recovered = status(&conn, at(3643.0));
    assert_eq!(recovered.last_progress, Some(at(3641.0)));
    assert!(timeout(&mut conn, &recovered, at(7242.0)));
    assert!(!timeout(&mut conn, &recovered, at(7243.0)));
    assert!(!hub::cloud_tokens::record_progress(&conn, &grant, "run", None, at(7244.0)).unwrap());
    let comments = hub::tickets::comments(&conn, id.as_str()).unwrap();
    let note = &comments.last().unwrap().text;
    assert!(
        note.contains("no bundle") && note.contains("No earlier ref"),
        "{note}"
    );
    assert!(note.contains(&at(3641.0).to_string()), "{note}");
    assert_eq!(
        comments
            .iter()
            .filter(|c| c.text.contains("silent after a wake"))
            .count(),
        1
    );
}

#[test]
fn a_silent_worker_on_a_held_account_keeps_an_earlier_handoff() {
    let mut conn = hub_with_cloud();
    let id = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    claimed_by(&mut conn, &id, LAUNCHED, false);
    conn.execute(
        "UPDATE tickets SET provider = 'claude', tree = 'checkout',
        metadata = json_set(metadata, '$.saved_branch', 'refs/previous') WHERE id = ?1",
        [id.as_str()],
    )
    .unwrap();
    hub::provider_usage::record(
        &conn,
        &ignite_core::fleet::ProviderSample {
            provider: "claude".to_owned(),
            at: at(0.5),
            machine: "m-1".parse().unwrap(),
            status: "ok".to_owned(),
            label: Some("Weekly · all models".to_owned()),
            percent_used: Some(100.0),
            resets_at: Some(at(9000.0).to_string()),
            note: None,
        },
    )
    .unwrap();
    conn.execute(
        "INSERT INTO comments (ticket, n, author, at, text) VALUES
        (?1, 1, ?2, ?3, 'Tests started'), (?1, 2, 'other', ?3, 'Another update')",
        rusqlite::params![id.as_str(), LAUNCHED, at(20.0).to_string()],
    )
    .unwrap();
    let observed = crate::routes::dispatch::machines::cloud::open_sessions(&conn, at(3600.0))
        .unwrap()
        .pop()
        .unwrap();
    let request = json!({"ticket": id, "session": LAUNCHED, "observed": observed,
                         "reason": "silent after a wake", "saved": "refs/new"});
    let (_, reply) = private_call(&mut conn, "/cloud/sessions/release", &request, at(3601.0));
    assert_eq!(reply, json!({"released": true}));
    let (saved, note) = saved_and_note(&conn, &id);
    assert_eq!(saved, Some(json!("refs/previous")));
    assert!(note.contains("ticket comment #1"), "{note}");
    assert!(note.contains("Weekly") && note.contains("100%"), "{note}");
    assert!(
        note.contains("no bundle") && note.contains("earlier handoff in refs/previous"),
        "{note}"
    );
}

const CODEX: &str = "c91d3ac9-24ce-496b-b07c-acb51447d10a";

/// Records one completed `verb`, plus two newer records that cannot supply its outcome.
fn record_completed(conn: &mut Connection, id: &TicketId, verb: &str) -> u64 {
    use ignite_core::protocol::{Class, Outcome, hub::Record};

    let completed = Record {
        verb: verb.to_owned(),
        ticket: Some(id.clone()),
        session: Some(CODEX.parse().unwrap()),
        family: Some("igcw_deadbeef".to_owned()),
        outcome: Some(Outcome::Pass),
        ..Record::timing(
            format!("cloud-{CODEX}").parse().unwrap(),
            Class::Batch,
            at(4.5),
            "test".to_owned(),
        )
    };
    let mut other = completed.clone();
    other.session = Some(LAUNCHED.parse().unwrap());
    other.at = at(5.0);
    let mut unfinished = completed.clone();
    unfinished.at = at(5.5);
    unfinished.outcome = Some(Outcome::Incomplete);
    hub::records::insert(conn, &[completed, other, unfinished]).unwrap()[0].0
}

#[test]
fn a_failed_codex_turn_reports_which_records_and_bundles_reached_the_hub() {
    // The worker's last progress report came from a `check`. A completion record of a `test`
    // does not settle it; one of the `check` itself does.
    for (checked_out, pushed, completed) in [
        (true, true, Some("test")),
        (true, false, Some("check")),
        (true, false, Some("test")),
        (true, false, None),
        (false, false, None),
    ] {
        let mut conn = hub_with_cloud();
        let id = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
        claimed_by(&mut conn, &id, CODEX, false);
        conn.execute(
            "UPDATE tickets SET tree = ?2, allocation = 7 WHERE id = ?1",
            rusqlite::params![id.as_str(), checked_out.then_some("checkout")],
        )
        .unwrap();
        conn.execute(
            "UPDATE cloud_tokens SET progress_at = ?1, progress_verb = 'check' WHERE hash = 'work-hash'",
            [at(3.0).to_string()],
        )
        .unwrap();
        let observed = cloud_status(&conn, at(4.0))
            .unwrap()
            .unwrap()
            .sessions
            .remove(0);
        assert_eq!(observed.session.is_some(), checked_out);
        let saved = format!("refs/ignite/tickets/{id}");
        // A bundle and records can arrive after the launcher read status. They are read under
        // the same write lock as the release.
        if pushed {
            hub::cloud_tokens::mark_bundle_pushed(&conn, "work-hash", at(5.0)).unwrap();
        }
        let record_id = completed.map(|verb| (verb, record_completed(&mut conn, &id, verb)));
        let reason = if completed.is_some() {
            "turn failed in Codex Cloud (legacy adapter report without a category)"
        } else {
            "turn failed in Codex Cloud (no provider error details, tool started)"
        };
        let request = json!({"ticket": id, "session": CODEX, "observed": observed,
                             "reason": reason, "saved": saved});
        let (_, reply) = private_call(&mut conn, "/cloud/sessions/release", &request, at(6.0));
        assert_eq!(reply, json!({"released": true}));
        let (_, reply) = private_call(&mut conn, "/cloud/sessions/release", &request, at(7.0));
        assert_eq!(reply, json!({"released": false}));
        let (recorded, note) = saved_and_note(&conn, &id);
        assert_eq!(recorded, pushed.then(|| json!(saved)));
        assert!(note.contains(reason), "{note}");
        assert!(note.contains(&at(3.0).to_string()), "{note}");
        assert!(
            note.contains("without a completion record is unknown"),
            "{note}"
        );
        assert!(!note.contains("igcw_"), "{note}");
        assert_names_the_last_operation(&note, record_id);
        if pushed {
            assert!(note.contains("`ignite start` resumes"), "{note}");
        } else {
            assert!(
                note.contains("no bundle") && note.contains("No earlier ref"),
                "{note}"
            );
            assert!(!note.contains("was saved"), "{note}");
        }
        let released = hub::tickets::load(&conn, id.as_str()).unwrap().unwrap();
        assert_eq!(released.allocation, Some(7));

        let next = CloudWorker {
            ticket: id.clone(),
            machine: format!("cloud-{LAUNCHED}").parse().unwrap(),
            session: LAUNCHED.parse().unwrap(),
        };
        conn.execute(
            "UPDATE tickets SET status = 'in_progress', assignee = ?2, session = ?2,
             machine = ?3, claimed_at = ?4 WHERE id = ?1",
            rusqlite::params![
                id.as_str(),
                LAUNCHED,
                next.machine.as_str(),
                at(8.0).to_string()
            ],
        )
        .unwrap();
        let claim = claim_for_cloud(&mut conn, &next, "next-checkout".parse().unwrap(), at(9.0));
        assert_eq!(claim.status, 200);
        let brief: ignite_core::protocol::hub::TicketBrief =
            serde_json::from_slice(&claim.body).unwrap();
        assert_eq!(
            brief.codex_handoff.as_deref(),
            note.strip_prefix("Released: ")
        );
        a_late_report_leaves_the_successor_alone(&mut conn, &id, &next, &brief);
    }
}

/// The note names the `check` that last reported progress at 3 s, and says whether the
/// completion record `record`, a verb and its record ID, settles it.
fn assert_names_the_last_operation(note: &str, record: Option<(&str, u64)>) {
    assert!(
        note.contains(&format!(
            "last attached command, `check`, reported progress at {}",
            at(3.0)
        )),
        "{note}"
    );
    let unfinished = format!(
        "The `check` that reported progress at {} has no completion record, so its outcome is unknown.",
        at(3.0)
    );
    if let Some((verb, id)) = record {
        assert!(
            note.contains(&format!(
                "completed command was `{verb}` (record #{id}, outcome pass)"
            )),
            "{note}"
        );
        let settled = verb == "check";
        assert_eq!(note.contains("do not repeat it"), settled, "{note}");
        assert_eq!(note.contains(&unfinished), !settled, "{note}");
    } else {
        assert!(note.contains("no completed command record"), "{note}");
        assert!(note.contains(&unfinished), "{note}");
    }
}

/// The failed thread reports late. Its token died with the release, so its progress is refused
/// and the successor keeps its claim. A record it still delivers names the old session, and is
/// neither part of the successor's handoff nor the successor's work.
fn a_late_report_leaves_the_successor_alone(
    conn: &mut Connection,
    id: &TicketId,
    next: &CloudWorker,
    brief: &ignite_core::protocol::hub::TicketBrief,
) {
    {
        let grant = hub::cloud_tokens::Grant {
            hash: "work-hash".to_owned(),
            scope: ignite_core::protocol::cloud::TokenScope::Work,
            ticket: id.clone(),
            session: CODEX.parse().unwrap(),
            filing_until: None,
        };
        assert!(
            !hub::cloud_tokens::record_progress(conn, &grant, "check", None, at(10.0)).unwrap()
        );
        record_completed(conn, id, "land");
        let live = hub::tickets::load(conn, id.as_str()).unwrap().unwrap();
        assert_eq!(live.assignee.as_deref(), Some(LAUNCHED));
        let again = claim_for_cloud(conn, next, "next-checkout".parse().unwrap(), at(11.0));
        let again: ignite_core::protocol::hub::TicketBrief =
            serde_json::from_slice(&again.body).unwrap();
        assert_eq!(again.codex_handoff, brief.codex_handoff);
    }
}

#[test]
fn a_failed_codex_turn_cannot_release_a_replacement_claim() {
    let mut conn = hub_with_cloud();
    let id = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
    claimed_by(&mut conn, &id, CODEX, true);
    conn.execute(
        "UPDATE tickets SET tree = 'checkout' WHERE id = ?1",
        [id.as_str()],
    )
    .unwrap();
    let observed = cloud_status(&conn, at(2.0))
        .unwrap()
        .unwrap()
        .sessions
        .remove(0);

    conn.execute(
        "UPDATE tickets SET assignee = ?2, session = ?2, machine = ?3, claimed_at = ?4,
         metadata = json_set(metadata, '$.saved_branch', 'refs/replacement') WHERE id = ?1",
        rusqlite::params![
            id.as_str(),
            LAUNCHED,
            format!("cloud-{LAUNCHED}"),
            at(3.0).to_string()
        ],
    )
    .unwrap();
    let request = json!({"ticket": id, "session": CODEX, "observed": observed,
                         "reason": "Codex worker was interrupted", "saved": "refs/old"});
    let (_, reply) = private_call(&mut conn, "/cloud/sessions/release", &request, at(4.0));
    assert_eq!(reply, json!({"released": false}));
    let live = hub::tickets::load(&conn, id.as_str()).unwrap().unwrap();
    assert_eq!(live.assignee.as_deref(), Some(LAUNCHED));
    assert_eq!(live.metadata["saved_branch"], json!("refs/replacement"));
    assert!(
        !saved_and_note(&conn, &id)
            .1
            .contains("Codex worker was interrupted")
    );
}
