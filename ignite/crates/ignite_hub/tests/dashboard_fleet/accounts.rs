//! How the pages tell two Claude accounts, the providers `claude` and `claude-b`, apart.

use super::*;

use ignite_store::hub::transcripts;

const ONE_ACCOUNT: &str = r#"
[pool.cli.claude]
program = "claude"
"#;

const SECOND_ACCOUNT: &str = r#"
[pool.cli.claude-b]
program = "claude"
dialect = "claude"
env = { CLAUDE_CONFIG_DIR = "~/.claude-b" }

[pool.cli.claude-api]
program = "claude"
dialect = "claude"
"#;

const LOCAL: &str = "cli-claude-b-0a1b2c3d";
const EARLIER: &str = "cli-claude-99999999";
const CLOUD: &str = "cse_01AbCdEfGhIjKlMnOpQrStUv";

/// `TT1` in progress locally on `claude-b`, after a session on `claude` gave it up, `TT2` in
/// progress in the cloud on `claude-b`, and `TT3` in a desktop session.
fn seed_accounts(conn: &Connection) {
    conn.execute_batch(&format!(
        "INSERT INTO tickets (id, title, type, status, labels, notes, provider, assignee, session,
                              machine, tree, claimed_at, created_at, updated_at, created_by, version)
         VALUES
           ('TT1', 'Worked locally', 'task', 'in_progress', '[]', '', 'claude-b', '{LOCAL}',
            '{LOCAL}', 'm-j', 'tree-04', '{NOW}', '{NOW}', '{NOW}', 'x', 1),
           ('TT2', 'Worked in the cloud', 'task', 'in_progress', '[]', '', 'claude-b', '{CLOUD}',
            '{CLOUD}', 'cloud-{CLOUD}', 'checkout', '{NOW}', '{NOW}', '{NOW}', 'x', 1),
           ('TT3', 'Worked in the app', 'task', 'in_progress', '[]', '', NULL, 'local_d',
            'local_d', 'm-j', 'tree-05', '{NOW}', '{NOW}', '{NOW}', 'x', 1);
         INSERT INTO transcript_lines (machine, session, ticket, turn, line_index, kind, text, stored_at)
         VALUES ('m-j', '{EARLIER}', 'TT1', 1, 0, 'text', 'Reading', '{NOW}'),
                ('m-j', '{LOCAL}', 'TT1', 1, 0, 'text', 'Reading', '{NOW}');"
    ))
    .unwrap();
    let now = Timestamp::parse(NOW).unwrap();
    transcripts::record_account(conn, CLOUD, "claude-b", now).unwrap();
}

/// The page at `path` on a hub configured by `toml`.
fn configured(conn: &Connection, toml: &str, path: &str) -> String {
    let config = Config::parse("ignite.toml", &format!("{FLEET_CONFIG}{toml}")).unwrap();
    let request = Request {
        method: "GET".to_owned(),
        path: path.to_owned(),
        query: Vec::new(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let site = Site {
        project: "proj",
        private: true,
        pool: Some(&config.pool),
        ..Site::default()
    };
    let response = serve_with(conn, &request, &site, Timestamp::parse(NOW).unwrap()).unwrap();
    assert_eq!(response.status, 200, "{path}");
    String::from_utf8(response.body).unwrap()
}

fn two() -> String {
    format!("{ONE_ACCOUNT}{SECOND_ACCOUNT}")
}

#[test]
fn a_ticket_page_names_the_account_while_it_is_worked_and_after_it_closes() {
    let conn = seeded();
    seed_accounts(&conn);
    let row = "<dt>Account</dt><dd>claude-b</dd>";
    for ticket in ["/TT1", "/TT2"] {
        let page = configured(&conn, &two(), ticket);
        assert!(page.contains(row), "{page}");
    }
    // Landing and closing clear the ticket's provider.
    conn.execute_batch(
        "UPDATE tickets SET status = 'closed', provider = NULL WHERE id IN ('TT1', 'c3')",
    )
    .unwrap();
    for ticket in ["/TT1", "/TT2"] {
        let page = configured(&conn, &two(), ticket);
        assert!(page.contains(row), "{page}");
    }
    let desktop = configured(&conn, &two(), "/TT3");
    assert!(!desktop.contains("<dt>Account</dt>"), "{desktop}");
}

#[test]
fn the_session_page_names_the_account_and_each_tabs_when_they_differ() {
    let conn = seeded();
    seed_accounts(&conn);
    let page = configured(&conn, &two(), "/TT1/session");
    assert!(
        page.contains("<span class=\"c-session-account\">claude-b</span>"),
        "{page}"
    );
    assert!(page.contains("99999999</span> · claude<"), "{page}");
    let one = configured(&conn, ONE_ACCOUNT, "/TT1/session");
    assert!(!one.contains("c-session-account"), "{one}");
}

#[test]
fn the_home_strip_names_both_claude_accounts() {
    let conn = seeded();
    seed_accounts(&conn);
    let now = Timestamp::parse(NOW).unwrap();
    hub::provider_usage::record(
        &conn,
        &ProviderSample {
            machine: "m-j".parse().unwrap(),
            provider: "claude".to_owned(),
            at: now,
            status: "ok".to_owned(),
            label: Some("Weekly · all models".to_owned()),
            percent_used: Some(17.0),
            resets_at: Some("2026-11-20T00:00:00Z".to_owned()),
            note: None,
        },
    )
    .unwrap();
    let page = configured(&conn, &two(), "/");
    for account in ["claude", "claude-b"] {
        let name = format!("<span class=\"c-quota-name\">{account}</span>");
        assert!(page.contains(&name), "{page}");
    }
    assert!(page.contains("Running on this model · claude-b"), "{page}");
    // API billing through the same login is not an account.
    assert!(!page.contains("quota-claude-api"), "{page}");
    let one = configured(&conn, ONE_ACCOUNT, "/");
    assert!(!one.contains("c-quota-name"), "{one}");
    assert!(!one.contains("quota-claude-b"), "{one}");
    assert!(!one.contains("Running on this model ·"), "{one}");
}

#[test]
fn the_fleet_page_lists_both_accounts_with_their_running_tickets() {
    let conn = seeded();
    seed_accounts(&conn);
    let page = configured(&conn, &two(), "/fleet");
    // Both accounts are listed although neither has a setting or a usage sample. `claude-b`
    // runs the local ticket and the cloud one.
    provider_row(&page, "claude");
    let second = provider_row(&page, "claude-b");
    assert!(second.contains("2 of "), "{second}");
    assert!(second.contains("No usage reported"), "{second}");
}
