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
        json!({"op": "update", "id": id, "add_labels": ["attach-own"]}),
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
    assert!(refused.text().contains("no epic"), "{}", refused.text());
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

/// A declared coordinator uploads JSON reports to its direct parent or its own ticket and
/// retrieves them without duplicating on retry, while unrelated tickets, invalid files,
/// oversized bodies and unqualified sessions are refused.
#[test]
fn a_coordinator_uploads_and_retrieves_reports_on_itself_and_its_direct_parent() {
    let hubs = Hubs::start("coord-attachments");
    let grandparent = hubs.create("Grandparent", None);
    let epic = hubs.create("Direct epic", Some(&grandparent));
    let coord = hubs.create("Measure", Some(&epic));
    let sibling = hubs.create("Sibling", Some(&epic));
    let child = hubs.create("Child", Some(&coord));
    let worker = hubs.create("Plain worker", Some(&epic));
    let other = hubs.create("Unrelated", None);
    hubs.batch(&json!([
        {"op": "update", "id": coord, "add_labels": ["coordinator"]}
    ]));

    let tokens = hubs.session(&coord);
    let work = Some(tokens.work.as_str());
    let summary = br#"{"complete":10140,"blocked":42}"#;
    let report = br#"{"crates":["cards_1993"],"buckets":{"ok":10140}}"#;

    // Upload JSON summary and report to the direct parent, then retrieve both.
    let up_summary = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={epic}&name=summary.json&caption=Round%204"),
        work,
        summary,
    );
    assert_eq!(up_summary.status, 200, "{}", up_summary.text());
    assert_eq!(up_summary.json()["ticket"], epic.as_str());
    assert_eq!(up_summary.json()["name"], "summary.json");
    assert_eq!(up_summary.json()["media_type"], "application/json");
    assert_eq!(up_summary.json()["created_by"], SESSION);

    let up_report = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={epic}&name=report.json"),
        work,
        report,
    );
    assert_eq!(up_report.status, 200, "{}", up_report.text());
    assert_eq!(up_report.json()["name"], "report.json");

    let got_summary = hubs.cloud(
        "GET",
        &format!("/attachments/summary.json?ticket={epic}"),
        work,
        b"",
    );
    assert_eq!(got_summary.status, 200, "{}", got_summary.text());
    assert_eq!(got_summary.body, summary);

    let got_report = hubs.cloud(
        "GET",
        &format!("/attachments/report.json?ticket={epic}"),
        work,
        b"",
    );
    assert_eq!(got_report.status, 200, "{}", got_report.text());
    assert_eq!(got_report.body, report);

    // Retrying the same upload returns the existing row without duplicating the file.
    let retry = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={epic}&name=report.json"),
        work,
        report,
    );
    assert_eq!(retry.status, 200, "{}", retry.text());
    assert_eq!(retry.json()["name"], "report.json");
    assert_eq!(retry.json()["sha256"], up_report.json()["sha256"]);
    let listed = hubs.cloud("GET", &format!("/attachments?ticket={epic}"), work, b"");
    assert_eq!(listed.status, 200, "{}", listed.text());
    assert_eq!(
        listed.json().as_array().unwrap().len(),
        2,
        "{}",
        listed.text()
    );

    // Uploading to the coordinator's own ticket works with or without `?ticket=`.
    let own_explicit = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={coord}&name=shard-1.json"),
        work,
        summary,
    );
    assert_eq!(own_explicit.status, 200, "{}", own_explicit.text());
    assert_eq!(own_explicit.json()["ticket"], coord.as_str());
    let own_default = hubs.cloud("POST", "/attachments?name=shard-2.json", work, report);
    assert_eq!(own_default.status, 200, "{}", own_default.text());
    assert_eq!(own_default.json()["ticket"], coord.as_str());

    assert_attachment_upload_refusals(
        &hubs,
        &tokens,
        &epic,
        &worker,
        &[&grandparent, &sibling, &child, &other],
        report,
    );
}

fn assert_attachment_upload_refusals(
    hubs: &Hubs,
    tokens: &Tokens,
    epic: &str,
    worker: &str,
    forbidden_targets: &[&str],
    report: &[u8],
) {
    use ignite_core::protocol::attachments::MAX_ATTACHMENT_BYTES;

    let work = Some(tokens.work.as_str());
    for target in forbidden_targets {
        let refused = hubs.cloud(
            "POST",
            &format!("/attachments?ticket={target}&name=report.json"),
            work,
            report,
        );
        assert_eq!(refused.status, 403, "{target}: {}", refused.text());
    }
    let missing = hubs.cloud(
        "POST",
        "/attachments?ticket=T999&name=report.json",
        work,
        report,
    );
    assert_eq!(missing.status, 404, "{}", missing.text());

    for (name, body) in [("bad.json", &b"{not json"[..]), ("plot.svg", b"<svg/>")] {
        let invalid = hubs.cloud(
            "POST",
            &format!("/attachments?ticket={epic}&name={name}"),
            work,
            body,
        );
        assert_eq!(invalid.status, 415, "{name}: {}", invalid.text());
    }

    let oversized_len = MAX_ATTACHMENT_BYTES + 1;
    let mut stream = std::net::TcpStream::connect(hubs.cloud.as_ref().unwrap().address()).unwrap();
    let head = format!(
        "POST /cloud/v1/attachments?ticket={epic}&name=huge.json HTTP/1.1\r\n\
         Host: hub\r\nConnection: close\r\nAuthorization: Bearer {}\r\n\
         Content-Length: {oversized_len}\r\n\r\n",
        tokens.work
    );
    std::io::Write::write_all(&mut stream, head.as_bytes()).unwrap();
    let mut raw = Vec::new();
    std::io::Read::read_to_end(&mut stream, &mut raw).unwrap();
    let status_line = String::from_utf8_lossy(&raw);
    assert!(
        status_line.starts_with("HTTP/1.1 413 ") || status_line.starts_with("HTTP/1.0 413 "),
        "{status_line}"
    );

    for token in [Some(tokens.report.as_str()), None] {
        let refused = hubs.cloud(
            "POST",
            &format!("/attachments?ticket={epic}&name=report.json"),
            token,
            report,
        );
        assert_eq!(refused.status, 401, "{}", refused.text());
    }
    let worker_tokens = hubs.session(worker);
    for target in [worker, epic] {
        let refused = hubs.cloud(
            "POST",
            &format!("/attachments?ticket={target}&name=report.json"),
            Some(&worker_tokens.work),
            report,
        );
        assert_eq!(refused.status, 403, "{target}: {}", refused.text());
    }
}

/// Cloud coordinator uploads honor the open-ticket storage budget (507 when full, while retries
/// of an already-stored file still fit) and keep uploaded files invisible on the public listener.
#[test]
fn coordinator_attachment_uploads_enforce_storage_budget_and_private_visibility() {
    use ignite_core::config::Config;
    use ignite_hub::server::HubServer;

    let budget_config = CONFIG.replace(
        "project = \"pj\"",
        "project = \"pj\"\nattachment_budget_mb = 1",
    );
    let hubs = Hubs::start_with_config("coord-budget", &budget_config);
    let epic = hubs.create("Epic", None);
    let coord = hubs.create("Coord", Some(&epic));
    hubs.batch(&json!([
        {"op": "update", "id": coord, "add_labels": ["coordinator"]}
    ]));
    let tokens = hubs.session(&coord);
    let work = Some(tokens.work.as_str());

    let small = br#"{"ok":true}"#;
    let uploaded = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={epic}&name=report.json"),
        work,
        small,
    );
    assert_eq!(uploaded.status, 200, "{}", uploaded.text());
    let sha = uploaded.json()["sha256"].as_str().unwrap().to_owned();

    // A file larger than the 1 MiB budget is refused with 507, while retrying the already-stored
    // report still succeeds because deduplication adds zero bytes.
    let over_budget = format!("{{\"pad\":\"{}\"}}", "x".repeat(1_100_000));
    let full = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={epic}&name=big.json"),
        work,
        over_budget.as_bytes(),
    );
    assert_eq!(full.status, 507, "{}", full.text());
    let retry = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={epic}&name=report.json"),
        work,
        small,
    );
    assert_eq!(retry.status, 200, "{}", retry.text());

    // Uploaded attachments stay private: the public listener answers 404 to both paths.
    let public = HubServer {
        config: Config::parse("ignite.toml", &budget_config).unwrap(),
        listen: "127.0.0.1:0".to_owned(),
        database: hubs.dir.join("hub.sqlite"),
        wordmark: None,
    }
    .start_read_only()
    .unwrap();
    for path in [
        format!("/pj/api/tickets/{epic}/attachments/report.json"),
        format!("/attachments/{sha}"),
    ] {
        assert_eq!(send(public.address(), "GET", &path, None, b"").status, 404);
    }
    public.stop();
}

/// A fleet-assigned `attach-own` shard uploads a gzipped report bundle only to its own ticket,
/// a coordinator downloads it byte for byte, and undesignated workers, self-assignment, other
/// tickets and coordinator-only routes remain refused.
#[test]
fn an_attach_own_shard_round_trips_a_gzip_archive_on_its_own_ticket_only() {
    let hubs = Hubs::start("attach-own");
    let epic = hubs.create("Epic", None);
    let coord = hubs.create("Coordinator", Some(&epic));
    let shard = hubs.create("Shard", Some(&epic));
    let worker = hubs.create("Plain worker", Some(&epic));
    let other = hubs.create("Other", None);
    hubs.batch(&json!([
        {"op": "update", "id": coord, "add_labels": ["coordinator"]},
        {"op": "update", "id": shard, "add_labels": ["attach-own"]}
    ]));

    // Minimal valid gzip stream (header + empty deflate block + crc32 + isize).
    let gzip: &[u8] = &[
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let shard_tokens = hubs.session(&shard);
    let shard_work = Some(shard_tokens.work.as_str());
    let up = hubs.cloud(
        "POST",
        &format!("/attachments?ticket={shard}&name=shard-l001.tar.gz"),
        shard_work,
        gzip,
    );
    assert_eq!(up.status, 200, "{}", up.text());
    assert_eq!(up.json()["ticket"], shard.as_str());
    assert_eq!(up.json()["name"], "shard-l001.tar.gz");
    assert_eq!(up.json()["media_type"], "application/gzip");
    let retry = hubs.cloud(
        "POST",
        "/attachments?name=shard-l001.tar.gz",
        shard_work,
        gzip,
    );
    assert_eq!(retry.status, 200, "{}", retry.text());
    assert_eq!(retry.json()["sha256"], up.json()["sha256"]);

    let coord_tokens = hubs.session(&coord);
    let got = hubs.cloud(
        "GET",
        &format!("/attachments/shard-l001.tar.gz?ticket={shard}"),
        Some(&coord_tokens.work),
        b"",
    );
    assert_eq!(got.status, 200, "{}", got.text());
    assert_eq!(got.body, gzip);

    for target in [&epic, &coord, &other] {
        let path = format!("/attachments?ticket={target}&name=shard-l001.tar.gz");
        assert_eq!(
            hubs.cloud("POST", &path, shard_work, gzip).status,
            403,
            "{target}"
        );
    }
    for op in [
        json!({"op": "update", "id": shard, "add_labels": ["coordinator"]}),
        json!({"op": "update", "id": shard, "remove_labels": ["attach-own"]}),
    ] {
        assert_eq!(
            hubs.cloud(
                "POST",
                "/tickets",
                shard_work,
                json!({"ops": [op]}).to_string().as_bytes()
            )
            .status,
            400
        );
    }
    assert_eq!(
        hubs.cloud("GET", &format!("/plan?epic={epic}"), shard_work, b"")
            .status,
        403
    );
    assert_eq!(
        hubs.cloud(
            "POST",
            "/pj/api/artifacts/shard-l001.tar.gz",
            shard_work,
            gzip
        )
        .status,
        404
    );

    let worker_tokens = hubs.session(&worker);
    let worker_work = Some(worker_tokens.work.as_str());
    let own_path = format!("/attachments?ticket={worker}&name=shard-l001.tar.gz");
    assert_eq!(hubs.cloud("POST", &own_path, worker_work, gzip).status, 403);
    let self_assign =
        json!({"ops": [{"op": "update", "id": worker, "add_labels": ["attach-own"]}]});
    assert_eq!(
        hubs.cloud(
            "POST",
            "/tickets",
            worker_work,
            self_assign.to_string().as_bytes()
        )
        .status,
        400
    );
}
