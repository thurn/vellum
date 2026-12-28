//! What a session may still do after its own landing closed its ticket. On December 28, 2026 two
//! sessions saw landings killed for running out of memory, landed their own work, and then could
//! file no ticket about it: the hub answered HTTP 401 with no reason, because the landing had
//! ended their tokens.

use super::*;
use ignite_core::protocol::cloud::{CLOUD_ROUTES, TokenScope};

/// A session that landed its ticket `minutes` ago.
fn landed(hubs: &Hubs, minutes: f64) -> Tokens {
    let id = hubs.create("Cloud work", None);
    let tokens = hubs.session(&id);
    let claimed = hubs.cloud(
        "POST",
        "/claim",
        Some(&tokens.work),
        br#"{"tree":"checkout"}"#,
    );
    assert_eq!(claimed.status, 200, "{}", claimed.text());
    let body = cloud_landing(&id, SESSION);
    let reply = hubs.cloud("POST", "/landed", Some(&tokens.work), &body);
    assert_eq!(reply.status, 200, "{}", reply.text());
    if minutes > 0.0 {
        let at = now().plus_seconds(-60.0 * minutes).to_string();
        let moved = hubs
            .db()
            .execute(
                "UPDATE cloud_tokens SET landed_at = ?1 WHERE landed_at IS NOT NULL",
                [at],
            )
            .unwrap();
        assert_eq!(moved, 1, "only the work token records the landing");
    }
    tokens
}

fn post(hubs: &Hubs, tokens: &Tokens, path: &str, body: &Value) -> Reply {
    hubs.cloud(
        "POST",
        path,
        Some(&tokens.work),
        body.to_string().as_bytes(),
    )
}

fn fault() -> Value {
    json!({"op": "create", "fields": {"title": "Landings run out of memory",
                                      "labels": ["tier:high"]}})
}

/// How many tickets and comments the hub has, which no refused request changes.
fn written(hubs: &Hubs) -> (i64, i64) {
    hubs.db()
        .query_row(
            "SELECT (SELECT count(*) FROM tickets), (SELECT count(*) FROM comments)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap()
}

#[test]
fn a_session_files_a_ticket_and_comments_on_its_own_after_its_landing() {
    let hubs = Hubs::start("after-landing");
    let tokens = landed(&hubs, 14.0);
    let filed = post(&hubs, &tokens, "/tickets", &json!({"ops": [fault()]}));
    assert_eq!(filed.status, 200, "{}", filed.text());
    let new = filed.json()["results"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let author: String = hubs
        .db()
        .query_row(
            "SELECT created_by FROM tickets WHERE id = ?1",
            [&new],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(author, SESSION);

    for body in [
        json!({"text": "The fault is filed."}),
        json!({"id": tokens.ticket, "text": "It is about memory."}),
    ] {
        let said = post(&hubs, &tokens, "/comments", &body);
        assert_eq!(said.status, 200, "{}", said.text());
    }

    // A ticket filed then needs a tier, as one filed while the session held its ticket does.
    let bare = json!({"ops": [{"op": "create", "fields": {"title": "No tier"}}]});
    let refused = post(&hubs, &tokens, "/tickets", &bare);
    assert_eq!(refused.status, 400, "{}", refused.text());
    assert!(refused.text().contains("tier:"), "{}", refused.text());
}

#[test]
fn a_session_that_landed_may_do_nothing_else() {
    let hubs = Hubs::start("after-landing-only");
    let tokens = landed(&hubs, 0.0);
    let other = hubs.create("Someone else's", None);
    let own = tokens.ticket.as_str();
    let before = written(&hubs);
    let explains = |reply: &Reply, what: &str| {
        let text = reply.text();
        assert_eq!(reply.status, 401, "{what}: {text}");
        assert!(text.contains(&format!("landed {own}")), "{what}: {text}");
        assert!(text.contains("ignite ticket create"), "{what}: {text}");
        assert!(text.contains("Pacific"), "{what}: {text}");
    };

    // Every other route of the work token, claiming, saving work and landing included.
    let mut refused = 0;
    for route in CLOUD_ROUTES {
        if route.scope != Some(TokenScope::Work)
            || matches!(
                (route.method, route.path),
                ("POST", "/comments" | "/tickets")
            )
        {
            continue;
        }
        let path = route.path.replace("{id}", own).replace("{name}", "a.txt");
        let reply = hubs.cloud(route.method, &path, Some(&tokens.work), b"{}");
        explains(&reply, &format!("{} {path}", route.method));
        refused += 1;
    }
    assert!(refused > 20, "{refused} routes");

    let on_another = json!({"id": other, "text": "Hello."});
    explains(&post(&hubs, &tokens, "/comments", &on_another), "a comment");

    // Every other change to a ticket, and a new ticket the session would hold. Each refuses the
    // create beside it too.
    for op in [
        json!({"op": "claim", "id": other}),
        json!({"op": "update", "id": other, "set": {"priority": 0}}),
        json!({"op": "update", "id": own, "add_labels": ["tier:light"]}),
        json!({"op": "update", "id": "$0", "add_labels": ["tier:light"]}),
        json!({"op": "close", "id": other, "reason": "Done."}),
        json!({"op": "reopen", "id": own}),
        json!({"op": "defer", "id": other, "until": "2999-01-01T00:00:00Z"}),
        json!({"op": "comment", "id": other, "text": "Hello."}),
        json!({"op": "dep_add", "id": other, "on": "$0"}),
        json!({"op": "dep_remove", "id": other, "on": own}),
        json!({"op": "create", "fields": {"title": "Mine", "labels": ["tier:high"],
                                          "assignee": SESSION}}),
        json!({"op": "create", "fields": {"title": "Mine", "labels": ["tier:high"],
                                          "status": "in_progress"}}),
    ] {
        let reply = post(&hubs, &tokens, "/tickets", &json!({"ops": [fault(), op]}));
        explains(&reply, &op.to_string());
    }
    // A new ticket that a held review would wait on changes that review.
    let mut follow_up = fault();
    follow_up["block_held_review"] = json!(true);
    let reply = post(&hubs, &tokens, "/tickets", &json!({"ops": [follow_up]}));
    assert_eq!(reply.status, 400, "{}", reply.text());
    assert_eq!(written(&hubs), before, "a refused request writes nothing");
}

#[test]
fn fifteen_minutes_after_the_landing_nothing_is_allowed() {
    let hubs = Hubs::start("after-landing-late");
    let tokens = landed(&hubs, 15.0);
    let before = written(&hubs);
    for (path, body) in [
        ("/tickets", json!({"ops": [fault()]})),
        ("/comments", json!({"text": "Too late."})),
        ("/claim", json!({"tree": "checkout"})),
    ] {
        let refused = post(&hubs, &tokens, path, &body);
        let text = refused.text();
        assert_eq!(refused.status, 401, "{path}: {text}");
        assert!(text.contains("only 15 minutes"), "{path}: {text}");
        assert!(text.contains("final message"), "{path}: {text}");
    }
    assert_eq!(written(&hubs), before);
}

/// One way a session's hold on its ticket ends.
type End<'a> = &'a dyn Fn(&Tokens);

/// A session that gave its ticket back, closed it, or lost it to another session gets no such
/// time, even when the next holder lands the ticket.
#[test]
fn a_session_that_did_not_land_its_ticket_files_nothing() {
    let hubs = Hubs::start("no-landing");
    let released = |tokens: &Tokens| {
        let reply = post(&hubs, tokens, "/release", &json!({"reason": "I gave up."}));
        assert_eq!(reply.status, 200, "{}", reply.text());
    };
    let closed = |tokens: &Tokens| {
        let body = json!({"ticket": tokens.ticket, "reason": "Nothing to land."});
        let reply = post(&hubs, tokens, "/close", &body);
        assert_eq!(reply.status, 200, "{}", reply.text());
    };
    let taken_over = |tokens: &Tokens| {
        hubs.db()
            .execute(
                "UPDATE tickets SET assignee = 'someone-else', session = 'someone-else',
                    machine = 'm-1' WHERE id = ?1",
                [&tokens.ticket],
            )
            .unwrap();
        let body = json!({
            "ticket": tokens.ticket, "machine": "m-1", "session": "someone-else",
            "work": {"commits": ["3a9e4c1"], "files": ["src/a.rs"], "note": "Done"},
        });
        let reply = send(
            hubs.private(),
            "POST",
            "/pj/api/landed",
            Some(&hubs.machine_token),
            body.to_string().as_bytes(),
        );
        assert_eq!(reply.status, 200, "{}", reply.text());
    };
    let endings: [(&str, End<'_>); 3] = [
        ("released", &released),
        ("closed", &closed),
        ("taken over", &taken_over),
    ];
    for (ending, end) in endings {
        let id = hubs.create(ending, None);
        let tokens = hubs.session(&id);
        end(&tokens);
        for (path, body) in [
            ("/tickets", json!({"ops": [fault()]})),
            ("/comments", json!({"text": "One more thing."})),
        ] {
            let refused = post(&hubs, &tokens, path, &body);
            let text = refused.text();
            assert_eq!(refused.status, 401, "{ending}: {text}");
            assert!(
                text.contains(&format!("no longer holds {id}")),
                "{ending}: {text}"
            );
            assert!(text.contains("final message"), "{ending}: {text}");
        }
    }
}
