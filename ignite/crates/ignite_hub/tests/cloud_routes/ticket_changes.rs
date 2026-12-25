//! What a cloud session may change on tickets. Each limit that used to be here cost a fleet
//! machine's or a person's time: a session could not lower its own reserve, wait on the shards it
//! filed, unlink a dependency, or correct the tier of a ticket it had just filed. A cloud session
//! now changes tickets as a fleet worker does, except for who holds them.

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

fn file(hubs: &Hubs, tokens: &Tokens, ops: &Value) -> Reply {
    hubs.cloud(
        "POST",
        "/tickets",
        Some(&tokens.work),
        json!({ "ops": ops }).to_string().as_bytes(),
    )
}

/// On 2026-12-24 a cloud session filed a ticket without its tier and could not add it afterward,
/// so the ticket ran on the cheapest model.
#[test]
fn a_session_changes_any_ticket_as_a_fleet_worker_does() {
    let hubs = Hubs::start("any-ticket");
    let epic = hubs.create("The epic", None);
    let id = hubs.create("Cloud work", Some(&epic));
    let other = hubs.create("Someone else's", None);
    let stale = hubs.create("Obsolete", None);
    let tokens = hubs.session(&id);

    let changed = file(
        &hubs,
        &tokens,
        &json!([
            {"op": "create", "parent": epic,
             "fields": {"title": "Follow-up", "labels": ["tier:light"]}},
            {"op": "update", "id": "$0", "add_labels": ["tier:high"], "remove_labels": ["tier:light"]},
            {"op": "update", "id": id, "set": {"unfiled_minutes": 60, "allocation": 3},
             "add_labels": ["needs:gpu"], "set_meta": {"held": true}},
            {"op": "update", "id": other, "set": {"priority": 0}},
            {"op": "dep_add", "id": other, "on": stale},
            {"op": "dep_add", "id": other, "on": "$0", "kind": "related"},
            {"op": "comment", "id": stale, "text": "The follow-up covers this."},
            {"op": "dep_remove", "id": other, "on": stale},
            {"op": "close", "id": stale, "reason": "Covered by the follow-up."},
        ]),
    );
    assert_eq!(changed.status, 200, "{}", changed.text());
    let new = changed.json()["results"][0]["id"].clone();
    assert_eq!(
        ticket(&hubs, new.as_str().unwrap())["labels"],
        json!(["tier:high"])
    );
    let own = ticket(&hubs, &id);
    assert_eq!(own["unfiled_minutes"], 60, "{own}");
    assert_eq!(own["allocation"], 3, "{own}");
    assert_eq!(own["metadata"]["held"], true, "{own}");
    assert_eq!(ticket(&hubs, &other)["priority"], 0);
    assert_eq!(ticket(&hubs, &other)["blocked_by"], json!([]));
    assert_eq!(ticket(&hubs, &stale)["status"], "closed");
    let reopened = file(&hubs, &tokens, &json!([{"op": "reopen", "id": stale}]));
    assert_eq!(reopened.status, 200, "{}", reopened.text());
    assert_eq!(ticket(&hubs, &stale)["status"], "open");
}

/// Closing its own ticket in a batch would revoke the session's token before its work was saved,
/// and a container has no second checkout for another ticket.
#[test]
fn a_session_neither_takes_a_ticket_nor_ends_its_own_in_a_batch() {
    let hubs = Hubs::start("holding");
    let id = hubs.create("Cloud work", None);
    let other = hubs.create("Someone else's", None);
    let tokens = hubs.session(&id);
    for op in [
        json!({"op": "claim", "id": other}),
        json!({"op": "update", "id": other, "set": {"assignee": SESSION}}),
        json!({"op": "close", "id": id, "reason": "Done."}),
        json!({"op": "update", "id": id, "set": {"status": "closed"}}),
        json!({"op": "update", "id": id, "set": {"assignee": null}}),
    ] {
        let batch = json!([
            {"op": "create", "fields": {"title": "Never filed", "labels": ["tier:light"]}}, op
        ]);
        let refused = file(&hubs, &tokens, &batch);
        assert_eq!(refused.status, 400, "{op}: {}", refused.text());
        assert!(refused.text().contains(&id), "{op}: {}", refused.text());
    }
    assert_eq!(ticket(&hubs, &id)["status"], "in_progress");
    assert_eq!(ticket(&hubs, &other)["assignee"], Value::Null);
    let never: i64 = hubs
        .db()
        .query_row(
            "SELECT COUNT(*) FROM tickets WHERE title = 'Never filed'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(never, 0, "a refused batch files nothing");
}

/// The tier may come from the ticket's own label or an ancestor's. A person who holds no ticket
/// files without one.
#[test]
fn a_ticket_filed_while_working_another_needs_a_tier() {
    let hubs = Hubs::start("tiers");
    let tiered = hubs.create("Tiered epic", None);
    hubs.batch(&json!([{"op": "update", "id": tiered, "add_labels": ["tier:sonnet"]}]));
    let id = hubs.create("Cloud work", None);
    let tokens = hubs.session(&id);
    let bare = json!([{"op": "create", "fields": {"title": "Kernel change"}}]);
    let refused = file(&hubs, &tokens, &bare);
    assert_eq!(refused.status, 400, "{}", refused.text());
    assert!(
        refused.text().contains("Kernel change"),
        "{}",
        refused.text()
    );
    assert!(refused.text().contains("tier:"), "{}", refused.text());
    for op in [
        json!({"op": "create", "fields": {"title": "Own", "labels": ["tier:high"]}}),
        json!({"op": "create", "parent": tiered, "fields": {"title": "Inherited"}}),
        json!({"op": "create", "fields": {"title": "An epic", "type": "epic"}}),
    ] {
        let filed = file(&hubs, &tokens, &json!([op]));
        assert_eq!(filed.status, 200, "{op}: {}", filed.text());
    }
    hubs.batch(&bare);
}

/// A measuring ticket files three siblings, makes itself wait on them and clears its reserve in
/// one batch, which a stale version refuses whole.
#[test]
fn a_session_files_shards_waits_on_them_and_clears_its_reserve_at_once() {
    let hubs = Hubs::start("shards");
    let epic = hubs.create("The epic", None);
    let id = hubs.create("Measure", Some(&epic));
    let tokens = hubs.session(&id);
    let version = ticket(&hubs, &id)["version"].clone();
    let batch = |version: &Value| {
        let mut ops: Vec<Value> = (1..=3)
            .map(|n| {
                json!({"op": "create", "parent": epic,
                       "fields": {"title": format!("Shard {n}"), "labels": ["tier:light"]}})
            })
            .collect();
        ops.extend((0..3).map(|n| json!({"op": "dep_add", "id": id, "on": format!("${n}")})));
        ops.push(json!({"op": "update", "id": id, "set": {"unfiled_minutes": null}}));
        let body = json!({"if": [{"id": id, "version": version}], "ops": ops});
        hubs.cloud(
            "POST",
            "/tickets",
            Some(&tokens.work),
            body.to_string().as_bytes(),
        )
    };
    let stale = batch(&json!(1));
    assert_eq!(stale.status, 409, "{}", stale.text());
    let filed = batch(&version);
    assert_eq!(filed.status, 200, "{}", filed.text());
    let waits = ticket(&hubs, &id)["blocked_by"].to_string();
    for n in 0..3 {
        let new = filed.json()["results"][n]["id"].clone();
        let new = new.as_str().unwrap();
        assert!(waits.contains(new), "{waits}");
        // No shard waits on the session's unlanded ticket, which would be a cycle.
        assert!(!ticket(&hubs, new)["blocked_by"].to_string().contains(&id));
    }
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

    assert_a_round_applies_only_itself(&hubs, &tokens, &fleet_round, &busy);
    assert_eq!(ticket(&hubs, &playbook)["notes"], merged["notes"]);
}

/// The session cannot apply its sibling's round, and a fleet writer cannot apply a ticket that is
/// not a round.
fn assert_a_round_applies_only_itself(hubs: &Hubs, tokens: &Tokens, fleet_round: &str, busy: &str) {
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

/// A session uploads JSON reports to its epic and to its own ticket and retrieves them without
/// duplicating on retry, while invalid files, oversized bodies and other tokens are refused.
#[test]
fn a_session_uploads_and_retrieves_reports_on_any_ticket() {
    let hubs = Hubs::start("attachments-any");
    let epic = hubs.create("Direct epic", None);
    let coord = hubs.create("Measure", Some(&epic));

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

    // Uploading to the session's own ticket works with or without `?ticket=`.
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

    assert_attachment_upload_refusals(&hubs, &tokens, &epic, report);
}

fn assert_attachment_upload_refusals(hubs: &Hubs, tokens: &Tokens, epic: &str, report: &[u8]) {
    use ignite_core::protocol::attachments::MAX_ATTACHMENT_BYTES;

    let work = Some(tokens.work.as_str());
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
}

/// Cloud uploads honor the open-ticket storage budget (507 when full, while retries
/// of an already-stored file still fit) and keep uploaded files invisible on the public listener.
#[test]
fn attachment_uploads_enforce_storage_budget_and_private_visibility() {
    use ignite_core::config::Config;
    use ignite_hub::server::HubServer;

    let budget_config = CONFIG.replace(
        "project = \"pj\"",
        "project = \"pj\"\nattachment_budget_mb = 1",
    );
    let hubs = Hubs::start_with_config("coord-budget", &budget_config);
    let epic = hubs.create("Epic", None);
    let coord = hubs.create("Coord", Some(&epic));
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

/// A shard returns a gzipped report bundle on its own ticket, and the session that merges the
/// shards downloads it byte for byte.
#[test]
fn a_gzip_archive_round_trips_between_two_sessions() {
    let hubs = Hubs::start("gzip");
    let shard = hubs.create("Shard", None);
    let merge = hubs.create("Merge", None);
    // Minimal valid gzip stream (header + empty deflate block + crc32 + isize).
    let gzip: &[u8] = &[
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x03, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let shard_work = hubs.session(&shard).work;
    let up = hubs.cloud(
        "POST",
        "/attachments?name=shard-l001.tar.gz",
        Some(&shard_work),
        gzip,
    );
    assert_eq!(up.status, 200, "{}", up.text());
    assert_eq!(up.json()["ticket"], shard.as_str());
    assert_eq!(up.json()["media_type"], "application/gzip");
    let merge_work = hubs.session(&merge).work;
    let got = hubs.cloud(
        "GET",
        &format!("/attachments/shard-l001.tar.gz?ticket={shard}"),
        Some(&merge_work),
        b"",
    );
    assert_eq!(got.status, 200, "{}", got.text());
    assert_eq!(got.body, gzip);
    // Publishing an artifact stays with the fleet.
    let public = hubs.cloud(
        "POST",
        "/artifacts/shard-l001.tar.gz",
        Some(&shard_work),
        gzip,
    );
    assert_eq!(public.status, 404, "{}", public.text());
}
