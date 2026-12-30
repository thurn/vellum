//! A worker's own comments on its ticket count as its activity.

use super::*;

/// Sends `text` as a comment on the ticket of `grant`, through the cloud listener's route.
fn cloud_comment(
    conn: &mut Connection,
    grant: &hub::cloud_tokens::Grant,
    text: &str,
    now: Timestamp,
) {
    let unused = ignite_core::test_files::temp_dir();
    let attachments = crate::attachments::AttachmentFiles::new(unused.clone(), 1);
    let files = crate::routes::cloud::CloudFiles {
        attachments: &attachments,
        transcripts: &unused,
        bundles: &unused,
        target: None,
        test_paths: &[],
    };
    let call = crate::routes::cloud::CloudCall {
        route: crate::routes::cloud::route_of("POST", "/cloud/v1/comments").unwrap(),
        path: "/comments",
        query: &[],
        grant: Some(grant),
        body: &serde_json::to_vec(&json!({ "text": text })).unwrap(),
    };
    let reply = crate::routes::cloud::handle(conn, &call, &files, now);
    assert_eq!(reply.status, 200);
}

/// A Codex worker waited on a build that reports no progress. It was woken, commented that the
/// build still ran, and lost its ticket 30 minutes after the wake as if it had said nothing.
/// Its own comment now starts the 30 minutes again. Someone else's comment does not, and a
/// worker that says nothing more is still woken and given back.
#[test]
fn a_comment_by_the_worker_after_a_wake_keeps_its_ticket_until_it_is_silent_again() {
    use ignite_core::cli::cloud::{STALL_S, Watch, Watched, watch};
    use ignite_core::traits::Clock as _;

    for owner_comments in [true, false] {
        let mut conn = hub_with_cloud();
        let clock = ignite_core::fakes::FakeClock::new(at(0.0));
        let id = ticket(&mut conn, "engine work", &[], "engine/src/rules.rs");
        claimed_by(&mut conn, &id, CODEX, false);
        conn.execute(
            "UPDATE tickets SET tree = 'checkout', claimed_at = ?2 WHERE id = ?1",
            rusqlite::params![id.as_str(), at(200.0).to_string()],
        )
        .unwrap();
        let grant = |session: &str, hash: &str| hub::cloud_tokens::Grant {
            filing_until: None,
            hash: hash.to_owned(),
            scope: ignite_core::protocol::cloud::TokenScope::Work,
            ticket: id.clone(),
            session: session.parse().unwrap(),
        };
        let owner = grant(CODEX, "work-hash");
        let other = grant(LAUNCHED, "other-hash");
        let observe = |conn: &Connection, now| cloud_status(conn, now).unwrap().unwrap().sessions;
        let decide = |open: &ignite_core::protocol::cloud::OpenCloudSession, woken_at, now| {
            let watched = Watched {
                prompted_at: at(0.0),
                code_expires_at: at(STALL_S),
                claimed_at: Some(open.since),
                last_post: open.last_post,
                last_progress: open.last_progress,
                woken_at: Some(woken_at),
                started: open.session.is_some(),
                running_since: None,
            };
            watch(&watched, now)
        };
        let give_back = |conn: &mut Connection,
                         observed: &ignite_core::protocol::cloud::OpenCloudSession,
                         now| {
            let request = json!({"ticket": id, "session": CODEX, "observed": observed,
                                     "reason": "silent after a wake", "saved": "refs/saved"});
            let path = "/cloud/sessions/release";
            private_call(conn, path, &request, now).1["released"] == true
        };

        // The last attached command reported just before the claim, and the wake came at 1:52.
        assert!(hub::cloud_tokens::record_progress(&conn, &owner, "start", None, at(0.0)).unwrap());
        cloud_comment(&mut conn, &owner, "Written before the claim", at(100.0));
        assert_eq!(observe(&conn, at(300.0))[0].last_post, None);
        let woken = at(3325.0);
        clock.set(woken.plus_seconds(940.0));
        let before = observe(&conn, clock.now()).remove(0);
        let commented = clock.now();
        cloud_comment(&mut conn, &other, "Is this one stuck?", commented);
        assert_eq!(observe(&conn, commented)[0].last_post, None);
        if owner_comments {
            cloud_comment(&mut conn, &owner, "The count still builds", commented);
        }

        clock.set(woken.plus_seconds(STALL_S));
        let open = observe(&conn, clock.now()).remove(0);
        if !owner_comments {
            assert!(matches!(
                decide(&open, woken, clock.now()),
                Watch::Release(_)
            ));
            assert!(give_back(&mut conn, &open, clock.now()));
            continue;
        }
        assert_eq!(open.last_post, Some(commented));
        assert_eq!(decide(&open, woken, clock.now()), Watch::Wait);
        // A launcher that read the status before the comment is refused.
        assert!(!give_back(&mut conn, &before, clock.now()));

        // The comment holds the ticket for 30 minutes, then the worker is woken again.
        hub::cloud_tokens::mark_bundle_pushed(&conn, "work-hash", commented).unwrap();
        clock.set(commented.plus_seconds(STALL_S - 1.0));
        assert_eq!(decide(&open, woken, clock.now()), Watch::Wait);
        clock.advance(1.0);
        assert_eq!(decide(&open, woken, clock.now()), Watch::Wake);
        let woken = clock.now();
        clock.advance(STALL_S);
        let silent = observe(&conn, clock.now()).remove(0);
        assert!(matches!(
            decide(&silent, woken, clock.now()),
            Watch::Release(_)
        ));
        assert!(give_back(&mut conn, &silent, clock.now()));
        let (saved, note) = saved_and_note(&conn, &id);
        assert_eq!(saved, Some(json!("refs/saved")));
        for part in [
            "The last attached command, `start`, reported progress",
            "See ticket comment #3 for the worker's last update",
            "The last bundle from",
        ] {
            assert!(note.contains(part), "missing {part}: {note}");
        }
    }
}
