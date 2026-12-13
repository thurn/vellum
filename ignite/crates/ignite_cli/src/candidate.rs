//! An urgent cut is a normal authenticated hub write. The request names
//! a commit so a stale operator request cannot displace a newer pin.

use crate::client::session_from_env;
use crate::ticket::Hub;
use crate::ticket::http::{Failure, Result, usage};
use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::tipround::EarlyCut;

pub fn run(sha: &str) -> Reply {
    let env = |name: &str| std::env::var(name).ok();
    let actor = session_from_env(env).map_or_else(|| "ignite".to_owned(), |s| s.to_string());
    let cwd = std::env::current_dir().unwrap_or_default();
    Hub::load(&cwd, actor, env)
        .and_then(|hub| request(&hub, sha))
        .unwrap_or_else(Failure::into_reply)
}

fn request(hub: &Hub, sha: &str) -> Result<Reply> {
    if !matches!(sha.len(), 40 | 64) {
        return Err(usage("provide the full commit ID on staging"));
    }
    let commit = Commit::new(sha).map_err(usage)?;
    let cwd = std::env::current_dir().map_err(usage)?;
    let (path, text) = crate::ticket::http::find_config(&cwd)?;
    let repo = ignite_core::config::Config::parse(&path.to_string_lossy(), &text)
        .map_err(usage)?
        .repository;
    let staging = ignite_git::refs::remote_tip(&cwd, &repo.remote, &repo.staging)
        .map_err(|e| Failure::new(Exit::Unreachable, e))?;
    cut(hub, &commit, staging)
}

fn cut(hub: &Hub, commit: &Commit, staging: Commit) -> Result<Reply> {
    let command = ignite_core::tipround::shared::Command::Urgent {
        commit: commit.clone(),
        staging: Some(staging),
        reason: EarlyCut::Operator,
    };
    let body = serde_json::to_value(command).map_err(usage)?;
    let value = hub.post(&["tips", "shared"], &body, true)?.json()?;
    Ok(Reply {
        exit: Exit::Success,
        text: format!("Requested an urgent candidate including {commit}."),
        handle: None,
        json: Some(value),
    })
}

#[test]
fn an_authenticated_cli_can_request_a_cut_on_the_current_staging_commit() {
    use crate::args::{Cli, Command};
    use clap::Parser;
    use ignite_core::config::{Config, Os};
    use ignite_hub::server::HubServer;
    use ignite_store::hub::{self, candidate_round};
    use std::time::Duration;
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
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-cli-candidate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let database = dir.join("hub.sqlite");
    let conn = hub::open(&database).unwrap();
    let token = hub::tokens::issue(&conn, &"m-1".parse().unwrap()).unwrap();
    let mut config = Config::parse("ignite.toml", CONFIG).unwrap();
    config.candidate.enabled = true;
    config
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "m1".into());
    let mut policy = ignite_core::tipround::shared::Policy::from_config(&config);
    candidate_round::publish(&conn, &policy).unwrap();
    let server = HubServer {
        config,
        listen: "127.0.0.1:0".into(),
        database,
        wordmark: None,
    }
    .start()
    .unwrap();
    let client = |token| {
        Hub::new(
            &format!("http://{}", server.address()),
            "pj",
            token,
            "local_agent".into(),
            Duration::ZERO,
        )
    };
    let sha = "a".repeat(40);
    let Command::Candidate { urgent } =
        Cli::try_parse_from(["ignite", "candidate", "--urgent", &sha])
            .unwrap()
            .command
    else {
        panic!("missing operator command")
    };
    let commit = Commit::new(urgent).unwrap();
    let hub = client(Some(token));
    assert!(request(&hub, "aaaa").is_err());
    assert!(cut(&client(None), &commit, commit.clone()).is_err());
    assert!(cut(&hub, &commit, Commit::new("b".repeat(40)).unwrap()).is_err());
    assert_eq!(
        cut(&hub, &commit, commit.clone()).unwrap().exit,
        Exit::Success
    );
    policy.candidate.enabled = false;
    candidate_round::publish(&conn, &policy).unwrap();
    assert!(cut(&hub, &commit, commit.clone()).is_err());
    server.stop();
    drop(conn);
    let _ = std::fs::remove_dir_all(&dir);
}
