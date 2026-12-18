//! `ignite flaky` against a real hub on a random local port, with its database in a temporary
//! directory.

use std::time::Duration;

use clap::Parser;

use ignite_core::config::Config;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{CheckState, FlakyReport};
use ignite_hub::server::HubServer;
use ignite_hub::upkeep::Upkeep;
use ignite_store::hub::{self, check_state, checks, rows};

use super::execute;
use crate::args::{Cli, Command};
use crate::ticket::Hub;

const CONFIG: &str = r#"
[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = "trees"
checks = "checks"

[hub]
url = "http://127.0.0.1:0"
project = "pj"

[gate]
threshold = 0.004
cap = 400

[machine.m1]
os = "macos"
ticket_trees = 1
landing_trees = 1
trees_disk_gb = 10
floor = { batch = 1, tip = 1 }
"#;

fn run(hub: &Hub, line: &str) -> Reply {
    let Command::Flaky { command } = Cli::try_parse_from(line.split_whitespace())
        .unwrap()
        .command
    else {
        panic!("not flaky: {line}");
    };
    execute(hub, &command).unwrap_or_else(crate::ticket::Failure::into_reply)
}

fn assert_evidence(hub: &Hub, ticket: &str) {
    let evidence = run(hub, &format!("ignite flaky evidence {ticket}"));
    assert_eq!(evidence.exit, Exit::Success, "{}", evidence.text);
    assert!(
        evidence
            .text
            .contains("command m-1:1\nfirst line\nlast line")
    );
    let reports = evidence.json.unwrap();
    assert_eq!(reports[0]["check"], "unit:no-hash");
    assert_eq!(reports[0]["hash"], "");
    assert_eq!(reports[1]["check"], "unit:other");
    assert_eq!(reports[2]["hash"], "a".repeat(40));
}

/// `ignite flaky list` starts with how many switched-off checks have no owner.
fn assert_listed(hub: &Hub) {
    let listed = run(hub, "ignite flaky list");
    assert_eq!(listed.exit, Exit::Success, "{}", listed.text);
    assert!(
        listed
            .text
            .starts_with("every switched-off check has an open owner\noff      rust:a  flaky 0"),
        "{}",
        listed.text
    );
}

/// `ignite flaky off` gives the check an owner: its family's triage ticket, or `--ticket`.
fn assert_owners(hub: &Hub, holder: impl Fn() -> String, triage: &str, ticket: &str) {
    let with_token = hub;
    // Switched off again with no ticket named, it stays with its family's triage ticket.
    let off = run(with_token, "ignite flaky off rust:a -m again");
    assert_eq!(off.exit, Exit::Success, "{}", off.text);
    assert!(
        off.text
            .ends_with(&format!("owned by {triage} until it is back on or retired")),
        "{}",
        off.text
    );
    // `--ticket` names its owner, which then holds its regression.
    let named = run(
        with_token,
        &format!("ignite flaky off rust:a --ticket {ticket}"),
    );
    assert_eq!(named.exit, Exit::Success, "{}", named.text);
    assert_eq!(
        named.text,
        format!("rust:a was already off\nowned by {ticket} until it is back on or retired")
    );
    assert_eq!(holder(), ticket);
}

#[test]
fn flaky_commands_read_evidence_and_switch_checks() {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-cli-flaky-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let database = dir.join("hub.sqlite");
    let mut conn = hub::open(&database).unwrap();
    let token = hub::tokens::issue(&conn, &"m-1".parse().unwrap()).unwrap();
    checks::upsert(
        &mut conn,
        &[rows::Check {
            name: "rust:a".to_owned(),
            family: "rust".to_owned(),
            kind: "regression".to_owned(),
            state: "on".to_owned(),
            check_group: "group".to_owned(),
        }],
    )
    .unwrap();
    checks::set_state(&conn, "rust:a", CheckState::Off).unwrap();
    let now = "2026-11-17T12:00:00Z".parse().unwrap();
    let check = FlakyReport {
        check: "unit:other".parse().unwrap(),
        hash: "a".repeat(64).parse().unwrap(),
        commit: "aaaa".parse().unwrap(),
        machine: "m-1".parse().unwrap(),
        always: false,
        command: "m-1:1".to_owned(),
        output: "first line\nlast line".to_owned(),
        interrupted: false,
        failed_in_command: 0,
        ticket: None,
    };
    checks::register(&conn, check.check.as_str()).unwrap();
    checks::record_flaky(&conn, &check, now).unwrap();
    let pass = Upkeep::new(None).unwrap().pass(&mut conn, now).unwrap();
    assert_eq!(pass.checks_switched_off, ["unit:other"]);
    let ticket = &pass.tickets_filed[0];
    // The same pass gives the switched-off `rust:a` an owner: the family's triage ticket.
    let holder = || -> String {
        let sql = "SELECT ticket FROM regressions WHERE check_name = 'rust:a'";
        conn.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    let triage = holder();
    assert!(pass.tickets_filed.contains(&triage));
    // A ticket filed by an earlier hub can still carry imported records without command IDs.
    for (legacy, hash) in [
        ("unit:tree-hash", "a".repeat(40)),
        ("unit:no-hash", String::new()),
    ] {
        checks::register(&conn, legacy).unwrap();
        conn.execute(
            "INSERT INTO flaky (check_name, hash, commit_sha, machine, at, filed)
             VALUES (?1, ?2, 'aaaa', 'old-host', ?3, ?4)",
            [legacy, hash.as_str(), &now.to_string(), ticket],
        )
        .unwrap();
    }
    let running = HubServer {
        config: Config::parse("ignite.toml", CONFIG).unwrap(),
        listen: "127.0.0.1:0".to_owned(),
        database: database.clone(),
        wordmark: None,
    }
    .start()
    .unwrap();
    let client = |token: Option<String>| {
        Hub::new(
            &format!("http://{}", running.address()),
            "pj",
            token,
            "local_abc".to_owned(),
            Duration::ZERO,
        )
    };
    let with_token = client(Some(token));

    assert_evidence(&client(None), ticket);

    assert_listed(&client(None));

    let refused = run(&client(None), "ignite flaky on rust:a");
    assert_eq!(refused.exit, Exit::Usage, "{}", refused.text);

    let on = run(&with_token, "ignite flaky on rust:a -m fixed");
    assert_eq!(on.exit, Exit::Success, "{}", on.text);
    assert_eq!(on.text, "switched rust:a on (it was off)");
    assert_eq!(
        check_state::state(&conn, "rust:a").unwrap(),
        Some(CheckState::On)
    );
    let again = run(&with_token, "ignite flaky on rust:a");
    assert_eq!(again.text, "rust:a was already on");

    let listed = run(&with_token, "ignite flaky list");
    assert!(
        listed.text.contains("switched on by local_abc"),
        "{}",
        listed.text
    );
    assert_owners(&with_token, holder, &triage, ticket);
    let missing = run(&with_token, "ignite flaky off rust:nope");
    assert_ne!(missing.exit, Exit::Success, "{}", missing.text);

    running.stop();
    drop(conn);
    let _ = std::fs::remove_dir_all(&dir);
}
