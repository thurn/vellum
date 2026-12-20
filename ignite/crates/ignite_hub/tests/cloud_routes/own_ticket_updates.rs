//! An epic's design often tells a worker to file follow-ups and lower its own ticket's reserve
//! of unfiled work in one batch. Before the cloud creation route took `update` operations, a
//! cloud session could do only the first half, and the epic counted the reserve twice until a
//! person lowered it by hand.

use super::*;

fn ticket(hubs: &Hubs, id: &str) -> Value {
    send(
        hubs.private(),
        "GET",
        &format!("/pj/api/tickets/{id}"),
        Some(&hubs.machine_token),
        b"",
    )
    .json()
}

#[test]
fn a_session_updates_its_own_ticket_in_a_batch_with_a_create_and_no_other() {
    let hubs = Hubs::start("own-updates");
    let epic = hubs.create("The epic", None);
    let id = hubs.create("Cloud work", Some(&epic));
    let other = hubs.create("Someone else's", Some(&epic));
    hubs.batch(&json!([
        {"op": "update", "id": id, "set": {"unfiled_minutes": 240}}
    ]));
    let tokens = hubs.session(&id);
    let file = |batch: Value| {
        hubs.cloud(
            "POST",
            "/tickets",
            Some(&tokens.work),
            batch.to_string().as_bytes(),
        )
    };

    // A follow-up under the same epic and the lowered reserve go in one batch.
    let filed = file(json!({"ops": [
        {"op": "create", "parent": epic, "fields": {"title": "Follow-up"}},
        {"op": "update", "id": id,
         "set": {"unfiled_minutes": 60, "estimate_minutes": 45, "notes": "Filed the follow-up."},
         "add_labels": ["found-late"]},
    ]}));
    assert_eq!(filed.status, 200, "{}", filed.text());
    let new = filed.json()["results"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(ticket(&hubs, &new)["parent"], epic.as_str());
    let own = ticket(&hubs, &id);
    assert_eq!(own["unfiled_minutes"], 60, "{own}");
    assert_eq!(own["estimate_minutes"], 45, "{own}");
    assert_eq!(own["notes"], "Filed the follow-up.");
    assert!(own["labels"].to_string().contains("found-late"), "{own}");

    // Another ticket, a field a worker does not revise, a policy label or the metadata refuse
    // the whole batch, so its create files nothing.
    let refusals = [
        json!({"op": "update", "id": other, "set": {"unfiled_minutes": 0}}),
        json!({"op": "update", "id": id, "set": {"allocation": 3}}),
        json!({"op": "update", "id": id, "set": {"priority": 0}}),
        json!({"op": "update", "id": id, "set": {"parent": null}}),
        json!({"op": "update", "id": id, "add_labels": ["tier:fable"]}),
        json!({"op": "update", "id": id, "remove_labels": ["needs:gpu"]}),
        json!({"op": "update", "id": id, "set_meta": {"held": true}}),
        json!({"op": "update", "id": "$0", "set": {"unfiled_minutes": 0}}),
    ];
    for update in refusals {
        let refused = file(json!({"ops": [
            {"op": "create", "fields": {"title": "Never filed"}},
            update,
        ]}));
        assert_eq!(refused.status, 400, "{update}: {}", refused.text());
    }
    let never: i64 = hubs
        .db()
        .query_row(
            "SELECT COUNT(*) FROM tickets WHERE title = 'Never filed'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(never, 0);
    assert_eq!(ticket(&hubs, &other)["unfiled_minutes"], Value::Null);
    let own = ticket(&hubs, &id);
    assert_eq!(own["unfiled_minutes"], 60, "{own}");
    assert_eq!(own["allocation"], Value::Null, "{own}");
}

/// A ticket labeled `coordinator` that files shards and must wait on them used to need a fleet
/// machine, since only the private batch route took a `dep_add`. A cloud coordinator now files
/// three siblings, makes its own ticket wait on them and clears its reserve in one batch, while
/// a stale version, an edge it may not add or any change to another ticket files nothing.
#[test]
fn a_coordinator_files_shards_waits_on_them_and_clears_its_reserve_at_once() {
    let hubs = Hubs::start("coordinator");
    let epic = hubs.create("The epic", None);
    let id = hubs.create("Measure", Some(&epic));
    let other = hubs.create("Earlier work", Some(&epic));
    hubs.batch(
        &json!([{"op": "update", "id": id, "set": {"unfiled_minutes": 180},
                        "add_labels": ["coordinator"]}]),
    );
    let tokens = hubs.session(&id);
    let claimed = hubs.cloud(
        "POST",
        "/claim",
        Some(&tokens.work),
        br#"{"tree":"checkout"}"#,
    );
    assert_eq!(claimed.status, 200, "{}", claimed.text());
    let version = ticket(&hubs, &id)["version"].clone();
    let file = |batch: Value| {
        hubs.cloud(
            "POST",
            "/tickets",
            Some(&tokens.work),
            batch.to_string().as_bytes(),
        )
    };
    let shard = |n: usize| {
        json!({"op": "create", "parent": epic,
               "fields": {"title": format!("Shard {n}"), "labels": ["tier:light", "needs:fleet"]}})
    };
    let batch = |condition: Value, extra: Vec<Value>| {
        let mut ops = vec![shard(1), shard(2), shard(3)];
        ops.extend((0..3).map(|n| json!({"op": "dep_add", "id": id, "on": format!("${n}")})));
        ops.push(json!({"op": "update", "id": id, "set": {"unfiled_minutes": null}}));
        ops.extend(extra);
        json!({"if": [condition], "ops": ops})
    };
    let current = json!({"id": id, "version": version});

    // A stale version is a conflict, and an edge the coordinator may not add, a change to
    // another ticket or a close refuses the batch; none of them files a shard.
    let stale = file(batch(json!({"id": id, "version": 1}), Vec::new()));
    assert_eq!(stale.status, 409, "{}", stale.text());
    let refusals = [
        json!({"op": "update", "id": other, "set": {"notes": "Changed."}}),
        json!({"op": "dep_add", "id": other, "on": "$0"}),
        json!({"op": "dep_add", "id": id, "on": other}),
        json!({"op": "dep_add", "id": id, "on": "$3"}),
        json!({"op": "dep_add", "id": id, "on": "$1", "kind": "related"}),
        json!({"op": "dep_remove", "id": id, "on": "$0"}),
        json!({"op": "close", "id": other, "reason": "Not needed."}),
    ];
    for extra in refusals {
        let refused = file(batch(current.clone(), vec![extra.clone()]));
        assert_eq!(refused.status, 400, "{extra}: {}", refused.text());
        let text = refused.text();
        assert!(
            ["a cloud session", "a coordinator", "every operation"]
                .iter()
                .any(|reason| text.contains(reason)),
            "{extra}: {text}"
        );
    }
    let shards = |hubs: &Hubs| -> i64 {
        hubs.db()
            .query_row(
                "SELECT COUNT(*) FROM tickets WHERE title LIKE 'Shard %'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    assert_eq!(shards(&hubs), 0);
    assert_eq!(ticket(&hubs, &id)["unfiled_minutes"], 180);
    assert_eq!(ticket(&hubs, &other)["notes"], "");

    // The whole batch applies once. The coordinator waits on each shard, and no shard waits on
    // the coordinator, as one filed by a session holding unlanded work otherwise would.
    let filed = file(batch(current.clone(), Vec::new()));
    assert_eq!(filed.status, 200, "{}", filed.text());
    assert_eq!(shards(&hubs), 3);
    let filed: Vec<String> = (0..3)
        .map(|n| {
            filed.json()["results"][n]["id"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    let own = ticket(&hubs, &id);
    assert_eq!(own["unfiled_minutes"], Value::Null, "{own}");
    let waits = own["blocked_by"].to_string();
    for new in &filed {
        assert!(waits.contains(new.as_str()), "{own}");
        assert_eq!(ticket(&hubs, new)["parent"], epic.as_str());
        assert!(
            !ticket(&hubs, new)["blocked_by"].to_string().contains(&id),
            "{new} waits on the coordinator"
        );
    }
    let again = file(batch(current, Vec::new()));
    assert_eq!(again.status, 409, "{}", again.text());
    assert_eq!(shards(&hubs), 3);

    assert_only_a_labeled_ticket_adds_an_edge(&hubs, &tokens, &epic);
    assert_eq!(shards(&hubs), 3);
}

/// The coordinator's session cannot take the label off its ticket, and a session on a ticket
/// without it adds no edge, so its batch files nothing.
fn assert_only_a_labeled_ticket_adds_an_edge(hubs: &Hubs, tokens: &Tokens, epic: &str) {
    let id = &tokens.ticket;
    let unlabel = hubs.cloud(
        "POST",
        "/tickets",
        Some(&tokens.work),
        json!({"ops": [{"op": "update", "id": id, "remove_labels": ["coordinator"]}]})
            .to_string()
            .as_bytes(),
    );
    assert_eq!(unlabel.status, 400, "{}", unlabel.text());
    let plain = hubs.create("Plain work", Some(epic));
    let plain_tokens = hubs.session(&plain);
    let refused = hubs.cloud(
        "POST",
        "/tickets",
        Some(&plain_tokens.work),
        json!({"ops": [
            {"op": "create", "parent": epic, "fields": {"title": "Shard 4"}},
            {"op": "dep_add", "id": plain, "on": "$0"},
        ]})
        .to_string()
        .as_bytes(),
    );
    assert_eq!(refused.status, 400, "{}", refused.text());
    assert!(refused.text().contains("coordinator"), "{}", refused.text());
}

/// A maintenance round's playbook notes, as rounds before this one left them.
const PLAYBOOK_NOTES: &str = "\
Next theme: 1. Types
bugs.md reviewed through: aaaa111
Bug reports reviewed through: 2026-01-01T00:00:00Z

Recent rounds:
- Theme 2: an older round.

Candidates:
1. Types:
- an old type candidate
2. Modules:
- an old module candidate
";

fn private_post(hubs: &Hubs, path: &str, body: &Value) -> Reply {
    send(
        hubs.private(),
        "POST",
        &format!("/pj/api{path}"),
        Some(&hubs.machine_token),
        body.to_string().as_bytes(),
    )
}

/// Before the maintenance routes, a cloud round could neither list the active tickets and bug
/// reports its playbook reviews nor write the playbook's notes, so every round went to the
/// fleet. A cloud round now reads its context and merges its result, and a sibling round of
/// another theme that applied first keeps its candidates and its line in the recent rounds.
#[test]
fn a_cloud_maintenance_round_reads_its_context_and_keeps_a_sibling_rounds_theme() {
    let hubs = Hubs::start("maintenance");
    let filed = hubs.batch(&json!([
        {"op": "create", "fields": {"title": "The playbook", "type": "meta", "every_hours": 4,
         "labels": ["maintenance"], "body": "How to do a round.", "notes": PLAYBOOK_NOTES}},
        {"op": "create", "parent": "$0",
         "fields": {"title": "Round one", "labels": ["maintenance"], "body": "One round."}},
        {"op": "create", "parent": "$0",
         "fields": {"title": "Round two", "labels": ["maintenance"], "body": "One round."}},
        {"op": "create", "fields": {"title": "The app froze", "labels": ["bug-report"],
         "body": "It froze on the title screen."}},
        {"op": "create", "fields": {"title": "Busy work",
         "body": "Edit `engine/src/rules.rs`."}},
    ]));
    let id = |index: usize| filed["results"][index]["id"].as_str().unwrap().to_owned();
    let (playbook, cloud_round, fleet_round, report, busy) = (id(0), id(1), id(2), id(3), id(4));
    hubs.batch(&json!([
        {"op": "update", "id": fleet_round, "set_meta": {"maintenance_theme": 2}},
        {"op": "update", "id": report, "set_meta": {"reporter_email": "someone@example.com"}},
        {"op": "claim", "id": busy},
    ]));
    let tokens = hubs.session(&cloud_round);

    // The cloud round reads its context: the playbook, theme 1 from the notes, the busy ticket's
    // paths, and the bug report without its metadata.
    let read = hubs.cloud("POST", "/maintenance/context", Some(&tokens.work), b"{}");
    assert_eq!(read.status, 200, "{}", read.text());
    let context = read.json();
    assert_eq!(context["theme"], 1, "{context}");
    assert_eq!(context["playbook"]["id"], playbook.as_str());
    assert_eq!(context["playbook"]["notes"], PLAYBOOK_NOTES);
    let active = context["active"].as_array().unwrap();
    assert!(
        active
            .iter()
            .any(|work| work["id"] == busy.as_str()
                && work["paths"] == json!(["engine/src/rules.rs"])),
        "{context}"
    );
    assert_eq!(
        context["bug_reports"][0]["id"],
        report.as_str(),
        "{context}"
    );
    assert!(!context.to_string().contains("someone@example.com"));

    // The sibling round on the fleet reads, writes its own notes and applies first.
    // The `ignite` executable sends a GET to the private listener with no token, so the
    // context, which records what the round read, is a POST with the write token.
    let get = send(
        hubs.private(),
        "GET",
        "/pj/api/maintenance/context",
        Some(&hubs.machine_token),
        b"",
    );
    assert_eq!(get.status, 405, "{}", get.text());
    let sibling = private_post(
        &hubs,
        "/maintenance/context",
        &json!({"round": fleet_round}),
    );
    assert_eq!(sibling.status, 200, "{}", sibling.text());
    assert_eq!(sibling.json()["theme"], 2);
    hubs.batch(&json!([{"op": "update", "id": fleet_round, "set": {"notes":
        "Round: split a module (b2).\nCandidates:\n- the sibling's module candidate\n"}}]));
    let applied = private_post(&hubs, "/maintenance/apply", &json!({"round": fleet_round}));
    assert_eq!(applied.status, 200, "{}", applied.text());

    // The cloud round writes its result in its own notes, as it may, and applies it.
    let notes = "Round: newtype for ids (a1).\n\
                 bugs.md reviewed through: bbbb222\n\
                 Candidates:\n- the cloud round's type candidate\n";
    let own = hubs.cloud(
        "POST",
        "/tickets",
        Some(&tokens.work),
        json!({"ops": [{"op": "update", "id": cloud_round, "set": {"notes": notes}}]})
            .to_string()
            .as_bytes(),
    );
    assert_eq!(own.status, 200, "{}", own.text());
    let applied = hubs.cloud("POST", "/maintenance/apply", Some(&tokens.work), b"{}");
    assert_eq!(applied.status, 200, "{}", applied.text());
    assert_eq!(applied.json()["next_theme"], 2, "{}", applied.text());

    let merged = ticket(&hubs, &playbook);
    let merged_notes = merged["notes"].as_str().unwrap();
    assert!(
        merged_notes.contains(
            "1. Types:\n- the cloud round's type candidate\n\
             2. Modules:\n- the sibling's module candidate"
        ),
        "{merged_notes}"
    );
    assert!(merged_notes.contains(
        "Recent rounds:\n- Theme 1: newtype for ids (a1).\n- Theme 2: split a module (b2).\n"
    ));
    assert!(merged_notes.contains("bugs.md reviewed through: bbbb222"));
    assert_eq!(merged["body"], "How to do a round.");

    assert_playbook_is_read_only(&hubs, &tokens, &playbook, &fleet_round, &busy);
    assert_eq!(ticket(&hubs, &playbook)["notes"], merged["notes"]);
}

/// The session changes the playbook only through its own round's apply: not by a batch, not by
/// applying the sibling's round, and the hub's records on its round are its own to keep. A
/// fleet writer cannot apply a ticket that is not a round.
fn assert_playbook_is_read_only(
    hubs: &Hubs,
    tokens: &Tokens,
    playbook: &str,
    fleet_round: &str,
    busy: &str,
) {
    let cloud_round = &tokens.ticket;
    let refused = [
        json!({"ops": [{"op": "update", "id": playbook, "set": {"notes": "Overwritten."}}]}),
        json!({"ops": [{"op": "update", "id": playbook, "set": {"body": "Overwritten."}}]}),
        json!({"ops": [{"op": "update", "id": cloud_round,
                        "set_meta": {"maintenance_theme": 2}}]}),
    ];
    for batch in refused {
        let reply = hubs.cloud(
            "POST",
            "/tickets",
            Some(&tokens.work),
            batch.to_string().as_bytes(),
        );
        assert_eq!(reply.status, 400, "{batch}: {}", reply.text());
    }
    let other = json!({"round": fleet_round}).to_string();
    let reply = hubs.cloud(
        "POST",
        "/maintenance/apply",
        Some(&tokens.work),
        other.as_bytes(),
    );
    assert_eq!(reply.status, 403, "{}", reply.text());
    let reply = private_post(hubs, "/maintenance/apply", &json!({"round": busy}));
    assert_eq!(reply.status, 403, "{}", reply.text());
}
