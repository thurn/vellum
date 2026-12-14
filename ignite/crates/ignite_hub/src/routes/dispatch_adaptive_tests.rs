use super::super::Routing;
use super::super::tests::{at, file, free, open, post, register, start};
use super::*;
use ignite_core::fleet::CloudPolicy;
use ignite_core::ids::TicketId;
use ignite_store::hub::fleet_settings;
use serde_json::{Value, json};

fn create(conn: &mut Connection, title: &str, path: &str, cores: f64) -> TicketId {
    let id = file(conn, &[(title, &[], &[])]).remove(0);
    conn.execute(
        "UPDATE tickets SET body=?2,cores=?3 WHERE id=?1",
        params![id.as_str(), format!("Edit `{path}`."), cores],
    )
    .unwrap();
    id
}

fn record(conn: &Connection, id: &TicketId, machine: &str, cpu: f64, s: f64) {
    conn.execute(
        "INSERT INTO records(machine,ticket,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
        VALUES (?1,?2,'check','agent',0,30,?3,0,'hash',?4)",
        params![machine, id.as_str(), cpu, at(s).to_string()],
    )
    .unwrap();
}

fn finish(conn: &mut Connection, machine: &str, cpu: f64) {
    let path = "engine/cards/set/card.rs";
    let id = create(conn, "landed", path, 1.);
    conn.execute("UPDATE tickets SET status='closed',machine=?2,claimed_at=?3,landed_at=?4,landed=?5 WHERE id=?1",
       params![id.as_str(),machine,start().to_string(),at(210.).to_string(),json!({"commits":[],"files":[path],"note":"done"}).to_string()]).unwrap();
    record(conn, &id, machine, cpu, 180.);
}

fn ask(conn: &mut Connection, cloud: bool, s: f64) -> Value {
    let mut req = free("m-1", &[&format!("local_{s}")]);
    req["cloud"] = json!(cloud);
    req["explain"] = json!(true);
    let (status, reply) = post(conn, "/next", &req, at(s));
    assert_eq!(status, 200, "{reply}");
    reply
}

#[test]
fn thresholds_and_a_sparse_window_preserve_the_previous_decision_only_in_the_middle() {
    let mut s = Service::default();
    assert_eq!(s.minutes_to_drain(100.), None);
    s.observe(1801., 360.);
    assert_eq!(s.minutes_to_drain(31.), Some(31.));
    for _ in 0..3 {
        s.observe(1., 100.);
    }
    assert_eq!(s.minutes_to_drain(310.), Some(31.));
    assert!(!drain_paused(false, Some(30.)));
    assert!(drain_paused(false, Some(30.01)));
    assert!(drain_paused(true, Some(15.)));
    assert!(!drain_paused(true, Some(14.99)));
    assert!(!drain_paused(true, None));
}

#[test]
fn a_slow_portable_pool_still_allows_edits_and_resumes_after_the_work_finishes() {
    let mut db = open();
    register(&mut db);
    finish(&mut db, "m-1", 100.);
    let held = create(&mut db, "claimed", "engine/cards/set/card.rs", 1.);
    db.execute(
        "UPDATE tickets SET machine='m-1',status='in_progress',claimed_at=?2 WHERE id=?1",
        params![held.as_str(), at(220.).to_string()],
    )
    .unwrap();
    let heavy = create(&mut db, "next", "engine/cards/set/next.rs", 1.);
    let docs = create(&mut db, "editor", "docs/guide.md", 0.1);
    assert!(!enabled(&db).unwrap());
    publish(&db, true).unwrap();
    refresh(&mut db, at(240.)).unwrap();
    assert!(read(&db).unwrap().resources["portable"].paused);
    assert_eq!(ask(&mut db, false, 241.)["ticket"], docs.as_str());
    let waiting = ask(&mut db, false, 242.);
    assert!(
        waiting["nothing"].as_str().unwrap().contains("portable"),
        "{waiting}"
    );
    record(&db, &held, "m-1", 100., 250.);
    refresh(&mut db, at(315.)).unwrap();
    assert_eq!(ask(&mut db, false, 316.)["ticket"], heavy.as_str());
}

fn cloud_db() -> Connection {
    let mut conn = open();
    register(&mut conn);
    Routing{
        cloud:Some(serde_json::from_value(json!({
        "launch_tier":"haiku","launcher":"jarvis","environment":"test","repository":"https://example.com/repo","listener":"https://hub.example:8444"
        })).unwrap()),
        ..Routing::default()
    }.publish(&conn).unwrap();
    let mut cfg = fleet_settings::settings(&conn).unwrap();
    cfg.cloud = Some(CloudPolicy {
        enabled: true,
        max_sessions: 4,
        codex_sessions: 0,
    });
    fleet_settings::put(&mut conn, cfg.version, cfg, "operator", start()).unwrap();
    conn
}

#[test]
fn a_cloud_ask_prefers_a_card_until_its_own_class_exceeds_twice_the_local_cost() {
    for (cpu, enabled, preferred) in [
        (201., false, false),
        (200., true, true),
        (201., true, false),
    ] {
        let mut db = cloud_db();
        for _ in 0..3 {
            finish(&mut db, "m-1", 100.);
            finish(&mut db, "cloud-test", cpu);
        }
        // Both claims have the same creation time. Sibling IDs fix their
        // legacy order without depending on two randomly named epics.
        let ids = file(&mut db, &[("normal", &[], &[]), ("one card", &[], &[])]);
        let (ordinary, card) = (&ids[0], &ids[1]);
        for (id, path) in [
            (ordinary, "engine/src/main.rs"),
            (card, "engine/cards/set/paper.rs"),
        ] {
            db.execute(
                "UPDATE tickets SET body=?2, cores=1 WHERE id=?1",
                params![id.as_str(), format!("Edit `{path}`.")],
            )
            .unwrap();
        }
        publish(&db, enabled).unwrap();
        refresh(&mut db, at(239.)).unwrap();
        let reply = ask(&mut db, true, 240.);
        assert_eq!(
            reply["ticket"],
            if preferred {
                card.as_str()
            } else {
                ordinary.as_str()
            },
            "{reply}"
        );
        if enabled && !preferred {
            assert!(ask(&mut db, true, 241.)["nothing"].is_string());
            assert_eq!(ask(&mut db, false, 242.)["ticket"], card.as_str());
        }
    }
}

#[test]
fn rolling_costs_recover_per_class_and_rollback_clears_a_pause() {
    let mut db = cloud_db();
    for machine in ["m-1", "m-1", "m-1", "cloud-expensive", "cloud-expensive"] {
        finish(&mut db, machine, if machine == "m-1" { 100. } else { 201. });
    }
    publish(&db, true).unwrap();
    refresh(&mut db, at(239.)).unwrap();
    let cards = &read(&db).unwrap().classes["cards"];
    assert!(
        !cards.cloud.too_expensive(&cards.fleet),
        "two landings are too few"
    );
    finish(&mut db, "cloud-expensive", 201.);
    refresh(&mut db, at(300.)).unwrap();
    let expensive = read(&db).unwrap();
    let cards = &expensive.classes["cards"];
    assert!(cards.cloud.too_expensive(&cards.fleet));
    for _ in 0..3 {
        finish(&mut db, "cloud-cheap", 50.);
    }
    refresh(&mut db, at(361.)).unwrap();
    let recovered = read(&db).unwrap();
    let cards = &recovered.classes["cards"];
    assert!(!cards.cloud.too_expensive(&cards.fleet));
    write(&db, &expensive).unwrap();
    publish(&db, false).unwrap();
    assert!(!enabled(&db).unwrap());
    publish(&db, true).unwrap();
    assert!(read(&db).unwrap().classes.is_empty());
}

#[test]
fn a_native_pause_is_scoped_and_does_not_restrict_a_pinned_worker_or_a_repair() {
    let mut db = open();
    register(&mut db);
    let id = create(&mut db, "native", "client/main.rs", 1.);
    let mut ticket = queue::ready_for_cloud(&db, "m-1", at(1.))
        .unwrap()
        .into_iter()
        .find(|x| x.id == id)
        .unwrap();
    ticket.families.push(RequiredFamily {
        name: "native".to_owned(),
        platforms: ignite_core::manifest::Platforms::Each(vec![Os::Macos, Os::Linux]),
    });
    let mut policy = Snapshot {
        enabled: true,
        ..Snapshot::default()
    };
    policy.resources.insert(
        "macos".to_owned(),
        Drain {
            paused: true,
            minutes: Some(31.),
            ..Drain::default()
        },
    );
    assert!(policy.blocked(&ticket, Some(Os::Macos), false).is_some());
    assert!(policy.blocked(&ticket, Some(Os::Linux), false).is_none());
    ticket.holds_tip = true;
    assert!(policy.blocked(&ticket, Some(Os::Macos), false).is_none());
    ticket.holds_tip = false;
    ticket.pins.machine = Some("jarvis".into());
    assert!(policy.blocked(&ticket, Some(Os::Macos), false).is_none());
    ticket.pins.machine = None;
    ticket.saved_work = SavedWork::Finished;
    assert!(policy.blocked(&ticket, Some(Os::Macos), false).is_none());
}

#[test]
fn a_live_idle_cloud_launcher_gets_one_poll_for_cards_with_a_local_fallback() {
    let mut db = cloud_db();
    publish(&db, true).unwrap();
    let empty = ask(&mut db, true, 240.);
    assert!(empty["nothing"].is_string());
    let id = create(&mut db, "one card", "engine/cards/set/paper.rs", 1.);
    let local = ask(&mut db, false, 242.);
    assert!(
        local["nothing"]
            .as_str()
            .is_some_and(|s| s.contains("cloud")),
        "{local}"
    );
    let retry = ask(&mut db, false, 243.);
    assert_eq!(retry["ticket"], id.as_str(), "{retry}");
}
