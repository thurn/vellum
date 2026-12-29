//! A cloud session's first command and its ticket verbs against a real hub: a private listener,
//! where the test files the tickets and their attachments as the fleet would, and a cloud
//! listener, which is all the session talks to.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;

use ignite_core::config::Config;
use ignite_core::ids::TicketId;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::time::SystemClock;
use ignite_core::traits::Clock;
use ignite_daemon::cloud::CloudDir;
use ignite_hub::routes::dispatch::Routing;
use ignite_hub::server::{HubServer, RunningHub};
use ignite_store::hub::{self, cloud_tokens};

use super::start_with;
use crate::ticket::http::{CLOUD_REFUSAL, Failure, Hub};
use crate::ticket::{execute, parse};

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

const SESSION: &str = "cse_0123456789abcdefghijKLMN";

struct Hubs {
    dir: PathBuf,
    fleet: Hub,
    private: Option<RunningHub>,
    cloud: Option<RunningHub>,
}

impl Drop for Hubs {
    fn drop(&mut self) {
        self.private.take().unwrap().stop();
        self.cloud.take().unwrap().stop();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Hubs {
    fn start(name: &str) -> Hubs {
        let dir = ignite_core::test_files::temp_dir().join(format!("cli-cloud-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let conn = hub::open(&dir.join("hub.sqlite")).unwrap();
        let token = hub::tokens::issue(&conn, &"m-1".parse().unwrap()).unwrap();
        let server = HubServer {
            config: Config::parse("ignite.toml", CONFIG).unwrap(),
            listen: "127.0.0.1:0".to_owned(),
            database: dir.join("hub.sqlite"),
            wordmark: None,
        };
        let private = server.start().unwrap();
        let fleet = Hub::new(
            &format!("http://{}", private.address()),
            "pj",
            Some(token),
            "fleet".to_owned(),
            Duration::ZERO,
        );
        Hubs {
            cloud: Some(server.start_cloud(dir.clone()).unwrap()),
            private: Some(private),
            fleet,
            dir,
        }
    }

    fn listener(&self) -> String {
        format!("http://{}", self.cloud.as_ref().unwrap().address())
    }

    /// Runs `ignite ticket <line>` as a fleet machine.
    fn fleet(&self, line: &str) -> Reply {
        run(&self.fleet, line)
    }

    fn create(&self, title: &str, parent: Option<&str>) -> String {
        let parent = parent.map_or_else(String::new, |id| format!(" --parent {id}"));
        let reply = self.fleet(&format!("create {title}{parent}"));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let id = &reply.json.unwrap()["results"][0]["id"];
        id.as_str().unwrap().to_owned()
    }

    fn attach(&self, ticket: &str, name: &str, bytes: &[u8]) {
        let file = self.dir.join(name);
        std::fs::write(&file, bytes).unwrap();
        let reply = self.fleet(&format!("attach {ticket} {} --no-comment", file.display()));
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    }

    /// Reserves `ticket` for the cloud, mints its code and registers the session that the
    /// launcher started for it, as dispatch and the launcher do.
    fn code_for(&self, ticket: &str) -> String {
        let conn = hub::open(&self.dir.join("hub.sqlite")).unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO reservations (ticket, machine, session, expires_at)
             VALUES (?1, 'cloud', 'launcher', '2999-01-01T00:00:00Z')",
            [ticket],
        )
        .unwrap();
        let id = TicketId::new(ticket).unwrap();
        let code = cloud_tokens::mint_code(&conn, &id, SystemClock.now())
            .unwrap()
            .code;
        let session = SESSION.parse().unwrap();
        assert!(cloud_tokens::register_session(&conn, &id, &session, SystemClock.now()).unwrap());
        code
    }
}

fn run(hub: &Hub, line: &str) -> Reply {
    execute(hub, &parse(&format!("ignite ticket {line}"))).unwrap_or_else(Failure::into_reply)
}

fn cloud_hub(dir: &CloudDir) -> Hub {
    Hub::cloud(&dir.load().unwrap().unwrap(), Duration::ZERO)
}

#[test]
fn a_cloud_session_uses_the_ticket_verbs_and_a_bug_reports_files_through_the_cloud_listener() {
    let hubs = Hubs::start("reads");
    let epic = hubs.create("Reports", None);
    let bug = hubs.create("Doubled", Some(&epic));
    let other = hubs.create("Elsewhere", None);
    let report = json!({"summary": "drawn twice"}).to_string();
    hubs.attach(&bug, "report.json", report.as_bytes());
    hubs.attach(&epic, "plan.txt", b"the epic's plan\n");
    let dir = CloudDir {
        path: hubs.dir.join("run-ignite-cloud"),
    };

    let code = hubs.code_for(&bug);
    let started = start_with(&dir, &bug, &code, &hubs.listener(), |id| {
        run(&cloud_hub(&dir), &format!("show {id} --comments"))
    });
    assert_eq!(started.exit, Exit::Success, "{}", started.text);
    assert!(started.text.contains("Doubled"), "{}", started.text);
    assert!(started.text.contains(&format!("session {SESSION}")));
    assert!(
        started
            .text
            .contains("CLOUD-WORKER: working in a cloud container"),
        "{}",
        started.text
    );
    let saved = dir.load().unwrap().unwrap();
    assert_eq!(saved.tokens.ticket.as_str(), bug);
    assert_eq!(saved.listener, hubs.listener());

    // `just client bug` lists the report's attachments and fetches each by name.
    let hub = cloud_hub(&dir);
    let listed = run(&hub, &format!("attachment list {bug}"));
    assert_eq!(listed.exit, Exit::Success, "{}", listed.text);
    assert_eq!(
        listed.json.unwrap()["attachments"][0]["name"],
        "report.json"
    );
    let fetched = hubs.dir.join("fetched");
    let got = run(
        &hub,
        &format!("attachment get {bug} report.json -o {}", fetched.display()),
    );
    assert_eq!(got.exit, Exit::Success, "{}", got.text);
    assert_eq!(std::fs::read_to_string(&fetched).unwrap(), report);
    // An ancestor's attachment comes through the same route.
    let got = run(
        &hub,
        &format!("attachment get {epic} plan.txt -o {}", fetched.display()),
    );
    assert_eq!(got.exit, Exit::Success, "{}", got.text);
    assert_eq!(read(&fetched), "the epic's plan\n");

    // Any ticket reads, takes a comment, and a new ticket files, as on a fleet machine.
    let shown = run(&hub, &format!("show {other}"));
    assert_eq!(shown.exit, Exit::Success, "{}", shown.text);
    assert!(shown.text.contains("Elsewhere"), "{}", shown.text);
    let commented = run(&hub, &format!("comment {other} Seen-from-the-cloud"));
    assert_eq!(commented.exit, Exit::Success, "{}", commented.text);
    assert_eq!(commented.text, format!("commented on {other}"));
    let shown = hubs.fleet(&format!("show {other} --comments"));
    assert!(shown.text.contains("Seen-from-the-cloud"), "{}", shown.text);
    let filed = run(&hub, "create Found-while-working --labels tier:light");
    assert_eq!(filed.exit, Exit::Success, "{}", filed.text);
    let filed = filed.json.unwrap()["results"][0]["id"].clone();
    let shown = hubs.fleet(&format!("show {}", filed.as_str().unwrap()));
    assert!(shown.text.contains("Found-while-working"), "{}", shown.text);
    // The session corrects the ticket it filed, lists and closes others, as on a fleet machine.
    let filed = filed.as_str().unwrap();
    for command in [
        format!("update {filed} --add-label tier:high --remove-label tier:light"),
        format!("dep add {other} {filed}"),
        format!("dep remove {other} {filed}"),
        format!("defer {filed} --until 2999-01-01T00:00:00Z"),
        format!("undefer {filed}"),
        "list".to_owned(),
        "ready".to_owned(),
        "graph".to_owned(),
        format!("close {other} --reason Obsolete"),
        format!("reopen {other}"),
    ] {
        let done = run(&hub, &command);
        assert_eq!(done.exit, Exit::Success, "{command}: {}", done.text);
    }
    let shown = hubs.fleet(&format!("show {filed}"));
    assert_eq!(shown.json.unwrap()["labels"], json!(["tier:high"]));
    // Its own ticket ends only through the verbs that save its work.
    let refused = run(&hub, &format!("close {bug} --reason Done"));
    assert_eq!(refused.exit, Exit::Usage, "{}", refused.text);
    assert!(refused.text.contains("ignite release"), "{}", refused.text);
    // A ticket verb with no cloud route says so.
    let refused = run(&hub, "export");
    assert_eq!(refused.exit, Exit::Usage);
    assert_eq!(refused.text, CLOUD_REFUSAL);
}

#[test]
fn a_code_for_another_ticket_is_saved_and_named_and_a_retry_reuses_the_tokens() {
    let hubs = Hubs::start("other");
    let granted = hubs.create("Granted", None);
    let dir = CloudDir {
        path: hubs.dir.join("run-ignite-cloud"),
    };
    let code = hubs.code_for(&granted);
    let reply = start_with(&dir, "T999", &code, &hubs.listener(), |_| {
        unreachable!("the ticket is not shown")
    });
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply
            .text
            .contains(&format!("next     ignite start {granted}")),
        "{}",
        reply.text
    );
    assert!(dir.load().unwrap().is_some());
    // A code trades once, so a retry for the granted ticket claims it with the saved tokens.
    let again = start_with(&dir, &granted, &code, &hubs.listener(), |id| {
        Reply::text(Exit::Success, format!("claimed  {id}"))
    });
    assert_eq!(again.exit, Exit::Success, "{}", again.text);
    assert!(
        again
            .text
            .contains("uses the tokens an earlier start saved"),
        "{}",
        again.text
    );
    // The saved tokens are for the granted ticket only.
    let other = start_with(&dir, "T999", &code, &hubs.listener(), |_| unreachable!());
    assert_eq!(other.exit, Exit::Usage);
    assert!(other.text.contains("refused the code"), "{}", other.text);
}

/// Each call commits a file in the fixture and returns the new release revision.
fn releases(repo: &Path) -> impl Fn(&str, &str) -> ignite_core::ids::Commit + '_ {
    use ignite_core::ids::Commit;
    use std::fs;

    let git = move |args: &[&str]| {
        let output = std::process::Command::new("git")
            .current_dir(repo)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    move |file: &str, body: &str| {
        fs::write(repo.join(file), body).unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", file]);
        Commit::new(git(&["rev-parse", "HEAD"])).unwrap()
    }
}

/// After a delayed build the client can die before claiming its tree. Retry from
/// the original executable with the same code and an unrelated release change.
#[test]
fn a_checkout_retry_reuses_the_build_and_claims_once() {
    use std::fs;
    use std::sync::Arc;

    use ignite_core::ids::Commit;
    use ignite_core::protocol::hub::Claim;
    use ignite_core::traits::Hub as _;
    use ignite_daemon::cloud_hub::CloudHub;
    use ignite_daemon::cloud_progress::ProgressSink;
    use ignite_daemon::cloud_version::{Need, rebuild};
    use ignite_daemon::update::ExecutableStore;

    let hubs = Hubs::start("checkout-retry");
    let ticket = hubs.create("Retry", None);
    let code = hubs.code_for(&ticket);
    let dir = CloudDir {
        path: hubs.dir.join("session"),
    };
    let repo = hubs.dir.join("repo");
    let work = hubs.dir.join("work");
    fs::create_dir_all(repo.join("ignite/src")).unwrap();
    let release = releases(&repo);
    let original = release("ignite/src/main.rs", "fn main() {}");
    let own = ExecutableStore::new(hubs.dir.join("bin")).path(&original);
    fs::create_dir_all(own.parent().unwrap()).unwrap();
    fs::write(&own, "old").unwrap();
    let first = release(
        "ignite/Cargo.toml",
        "[package]\nname = \"ignite_cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
         [[bin]]\nname = \"ignite\"\npath = \"src/main.rs\"\n\n[workspace]\n",
    );
    let start = |revision: &Commit, retry: bool| {
        start_with(&dir, &ticket, &code, &hubs.listener(), |_| {
            let hub = Arc::new(CloudHub::new(dir.load().unwrap().unwrap()));
            let sink: Arc<dyn ProgressSink> = hub.clone();
            let build = rebuild(
                &repo,
                &own,
                revision,
                Need::Recent(&original),
                &work,
                Some(&sink),
            )
            .unwrap()
            .unwrap();
            assert_eq!(ExecutableStore::version_of(&build).as_ref(), Some(revision));
            if !retry {
                return Reply::text(Exit::Unreachable, "interrupted before claiming");
            }
            let claim = Claim {
                ticket: ticket.parse().unwrap(),
                machine: format!("cloud-{SESSION}").parse().unwrap(),
                session: SESSION.parse().unwrap(),
                tree: "checkout".parse().unwrap(),
                code: None,
            };
            hub.report_progress("checkout-daemon").unwrap();
            let brief = hub.claim(&claim).unwrap();
            assert_eq!(brief.ticket.id, claim.ticket);
            Reply::text(Exit::Success, "claimed")
        })
    };
    assert_eq!(start(&first, false).exit, Exit::Unreachable);
    let next = release("unrelated", "second release");
    fs::write(repo.join("saved"), "local work").unwrap();
    let reply = start(&next, true);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(read(&repo.join("saved")), "local work");
    let conn = hub::open(&hubs.dir.join("hub.sqlite")).unwrap();
    let history = hub::tickets::history(&conn, &ticket).unwrap();
    let entries = |field: &str| {
        history
            .iter()
            .filter_map(|row| {
                Some(serde_json::to_value(row).unwrap()["change"].get(field)?[1].clone())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(entries("cloud_worker_claim"), [json!(SESSION)]);
    assert_eq!(entries("cloud_checkout"), [json!(SESSION)]);
    let steps = entries("cloud_checkout_step");
    assert_eq!(
        steps
            .iter()
            .map(|step| step["step"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "checkout-binary",
            "checkout-build",
            "checkout-binary",
            "checkout-daemon"
        ]
    );
}

/// A session that got its container after its ticket was given back holds a refused code. It is
/// told to end at once, and nothing is claimed or saved.
#[test]
fn a_session_whose_code_was_ended_is_told_to_stop() {
    let hubs = Hubs::start("ended");
    let ticket = hubs.create("Given-back", None);
    let dir = CloudDir {
        path: hubs.dir.join("run-ignite-cloud"),
    };
    let ended = hubs.code_for(&ticket);
    // Minting another code for the ticket ends the first.
    hubs.code_for(&ticket);
    let reply = start_with(&dir, &ticket, &ended, &hubs.listener(), |_| {
        unreachable!("the ticket is not claimed")
    });
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply.text.contains("end this session now"),
        "{}",
        reply.text
    );
    assert!(dir.load().unwrap().is_none());
}

#[test]
fn wake_notice_warns_cloud_sessions_before_long_verbs_block() {
    for verb in ["check", "land", "test"] {
        let notice = super::wake_notice(verb, CloudProvider::Claude).unwrap();
        assert!(notice.contains(&format!("ignite {verb}")), "{notice}");
        assert!(notice.contains("wake"), "{notice}");
        assert!(notice.contains("end your turn now"), "{notice}");
        assert!(notice.contains("Monitor"), "{notice}");
        // A Codex thread's shell stays attached, so it is told to wait instead.
        let codex = super::wake_notice(verb, CloudProvider::Codex).unwrap();
        assert!(codex.contains(&format!("ignite {verb}")), "{codex}");
        for phrase in [
            "Wait for it to exit in this turn",
            "Keep waiting after two hours from turn start while this attached verb reports progress",
            "The shell invocation has its own two-hour timeout",
            "If the shell tool returns while the verb runs, keep reading the same command",
            "Other commands have a two-hour allowance from turn start",
            "The work token expires 24 hours after claim",
        ] {
            assert!(codex.contains(phrase), "missing {phrase}: {codex}");
        }
        assert!(!codex.contains("end your turn now"), "{codex}");
        // Only a landing goes on without its command, and the next `ignite land` joins it.
        for notice in [&notice, &codex] {
            assert_eq!(
                notice.contains("joins that landing"),
                verb == "land",
                "{notice}"
            );
        }
    }
    assert!(super::wake_notice("status", CloudProvider::Claude).is_none());
    assert!(super::wake_notice("start", CloudProvider::Codex).is_none());
}

#[test]
fn a_long_verb_piped_through_a_filter_is_refused_with_what_to_run() {
    for verb in ["check", "land", "test"] {
        let refused = super::piped_refusal(verb, true, false, CloudProvider::Claude).unwrap();
        assert_eq!(refused.exit, Exit::Usage);
        assert!(refused.text.contains("| tail"), "{}", refused.text);
        assert!(refused.text.contains("no pipe"), "{}", refused.text);
        // Written to a file or a terminal, or as JSON for another program, it runs.
        assert!(super::piped_refusal(verb, false, false, CloudProvider::Claude).is_none());
        assert!(super::piped_refusal(verb, true, true, CloudProvider::Claude).is_none());
        // A Codex thread waits on the attached command, whatever reads its output.
        assert!(super::piped_refusal(verb, true, false, CloudProvider::Codex).is_none());
    }
    assert!(super::piped_refusal("status", true, false, CloudProvider::Claude).is_none());
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn a_hub_command_is_refused_with_how_to_hand_the_ticket_on() {
    let refused = super::hub_command_refusal(&["ledger", "--hours", "24"]).unwrap();
    assert_eq!(refused.exit, Exit::Usage);
    assert!(refused.text.contains("ignite ledger"), "{}", refused.text);
    assert!(refused.text.contains("--needs fleet"), "{}", refused.text);
    // Every ticket verb runs.
    for args in [
        &["ticket", "update", "TX1", "--estimate", "30"][..],
        &["ticket", "list"],
        &["list", "--all"],
        &["ticket", "dep", "remove", "T1", "T2"],
        &["ticket", "close", "T1"],
        &["plan", "check", "EX1"],
        &["close", "-m", "done"],
        &["check"],
    ] {
        assert!(super::hub_command_refusal(args).is_none(), "{args:?}");
    }
}

/// `ignite ledger --cloud` on a fleet machine prints a cloud landing that the hub's records
/// describe, with the peaks and pack its session sent as the gate ended.
#[test]
fn the_cloud_ledger_lists_a_cloud_landing_with_its_peaks() {
    use ignite_core::protocol::Class;
    use ignite_core::protocol::hub::{DiskObservation, PackTaken, Record};

    const GB: u64 = 1 << 30;
    let hubs = Hubs::start("ledger");
    let id = hubs.create("Landed", None);
    let mut conn = hub::open(&hubs.dir.join("hub.sqlite")).unwrap();
    let now = SystemClock.now();
    let claimed_at = now.plus_seconds(-2700.0).to_string();
    let landed_at = now.plus_seconds(-60.0).to_string();
    conn.execute(
        "UPDATE tickets SET landed_at = ?2 WHERE id = ?1",
        [id.as_str(), &landed_at],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO history (ticket, seq, actor, at, change)
         SELECT id, version + 1, 'cse_1', ?2, ?3 FROM tickets WHERE id = ?1
         UNION ALL
         SELECT id, version + 2, 'cse_1', ?4, ?5 FROM tickets WHERE id = ?1",
        [
            id.as_str(),
            &claimed_at,
            &json!({
                "machine": [null, "cloud-cse_1"],
                "claimed_at": [null, claimed_at],
            })
            .to_string(),
            &landed_at,
            &json!({ "landed_at": [null, landed_at] }).to_string(),
        ],
    )
    .unwrap();
    let gate_end = Record {
        machine: "cloud-cse_1".parse().unwrap(),
        ticket: Some(id.parse().unwrap()),
        session: None,
        tree: None,
        verb: "disk-sample".to_owned(),
        class: Class::Land,
        family: Some("land".to_owned()),
        queued_s: 0.0,
        wall_s: 2400.0,
        cpu_s: 0.0,
        instructions: None,
        peak_mb: 6 * 1024,
        outcome: None,
        commit: None,
        ignite: "d97ed0e".to_owned(),
        at: now.plus_seconds(-50.0),
        bytes_freed: None,
        operation_id: None,
        build_reason: None,
        build_for: None,
        base: None,
        disk: Some(DiskObservation::Progress {
            min_free_bytes: Some(40 * GB),
            total_bytes: Some(100 * GB),
            packs: Some(Vec::<PackTaken>::new()),
        }),
        waiting_for: None,
        refusal: None,
        compile_units: Vec::new(),
    };
    hub::records::insert(&mut conn, &[gate_end]).unwrap();

    let reply = crate::ledger::execute(&hubs.fleet, 24.0, true).unwrap();
    assert_eq!(reply.exit, Exit::Success);
    let text = reply.text;
    assert!(
        text.starts_with("cloud: cloud landings, last 24 h"),
        "{text}"
    );
    assert!(text.contains(&format!("{id:8} claude landed ")), "{text}");
    assert!(
        text.contains("gate 40.0 min  building 0.0 min, testing 0.0 min, queued for cores 0.0 min  peak disk 60.0 GB, memory 6.0 GB  startup pack not recorded  gate refreshes none"),
        "{text}"
    );
    assert!(
        text.ends_with(
            "1 cloud landings, median gate 40.0 min over the 1 with gate time recorded\n\
             refusals: landings that ended without landing on any machine, last 24 h\n\
             0 refusals\n"
        ),
        "{text}"
    );
}

fn start_cloud_session(hubs: &Hubs, ticket: &str, name: &str) -> Hub {
    let dir = CloudDir {
        path: hubs.dir.join(name),
    };
    let code = hubs.code_for(ticket);
    let started = start_with(&dir, ticket, &code, &hubs.listener(), |id| {
        run(&cloud_hub(&dir), &format!("show {id}"))
    });
    assert_eq!(started.exit, Exit::Success, "{}", started.text);
    cloud_hub(&dir)
}

#[test]
fn a_cloud_session_attaches_reports_to_any_ticket_and_other_uploads_stay_refused() {
    let hubs = Hubs::start("coord-attach");
    let epic = hubs.create("Phase", None);
    let coord = hubs.create("Measure", Some(&epic));
    let other = hubs.create("Unrelated", None);

    let report_path = hubs.dir.join("ingest-measure-round4.json");
    let summary_path = hubs.dir.join("ingest-measure-round4.summary.json");
    let report = json!({"crates": 12, "complete": 10}).to_string();
    let summary = json!({"complete": 10, "blocked": 2}).to_string();
    std::fs::write(&report_path, &report).unwrap();
    std::fs::write(&summary_path, &summary).unwrap();

    let hub = start_cloud_session(&hubs, &coord, "coord-cloud");

    // The session attaches both JSON files to its epic and retrieves them.
    let attached = run(
        &hub,
        &format!(
            "attach {epic} {} {}",
            report_path.display(),
            summary_path.display()
        ),
    );
    assert_eq!(attached.exit, Exit::Success, "{}", attached.text);
    let listed = run(&hub, &format!("attachment list {epic}"));
    assert_eq!(listed.exit, Exit::Success, "{}", listed.text);
    assert_eq!(
        listed.json.unwrap()["attachments"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    for (name, expected) in [
        ("ingest-measure-round4.json", &report),
        ("ingest-measure-round4.summary.json", &summary),
    ] {
        let fetched = hubs.dir.join(format!("fetched-{name}"));
        let got = run(
            &hub,
            &format!("attachment get {epic} {name} -o {}", fetched.display()),
        );
        assert_eq!(got.exit, Exit::Success, "{}", got.text);
        assert_eq!(&read(&fetched), expected);
    }

    // Retrying the same upload does not duplicate the attachment on the epic.
    let retry = run(
        &hub,
        &format!("attach {epic} {} --no-comment", report_path.display()),
    );
    assert_eq!(retry.exit, Exit::Success, "{}", retry.text);
    let listed = run(&hub, &format!("attachment list {epic}"));
    assert_eq!(
        listed.json.unwrap()["attachments"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Its own ticket and an unrelated one take files too.
    let own = run(
        &hub,
        &format!("attach {coord} {} --no-comment", summary_path.display()),
    );
    assert_eq!(own.exit, Exit::Success, "{}", own.text);
    let unrelated = run(
        &hub,
        &format!("attach {other} {} --no-comment", report_path.display()),
    );
    assert_eq!(unrelated.exit, Exit::Success, "{}", unrelated.text);

    // Other raw-bytes writes remain refused in a cloud session.
    let Err(raw_refused) = hub.post_bytes(
        &["tickets", &epic, "other"],
        &[],
        report.as_bytes(),
        "application/json",
    ) else {
        panic!("other post_bytes paths must be refused in a cloud session");
    };
    assert_eq!(raw_refused.exit, Exit::Usage);
    assert_eq!(raw_refused.message, CLOUD_REFUSAL);
}

#[test]
fn a_cloud_session_lists_two_epics_files_a_batch_and_checks_the_same_plan_as_the_fleet() {
    let hubs = Hubs::start("plan");
    let config = format!(
        "{CONFIG}\n[pool.cloud]\nlauncher = \"m1\"\nenvironment = \"env_test\"\n\
         repository = \"https://example.com/repository\"\noffers = []\nlaunch_tier = \"haiku\"\n"
    );
    let conn = hub::open(&hubs.dir.join("hub.sqlite")).unwrap();
    Routing::from_config(&Config::parse("ignite.toml", &config).unwrap())
        .publish(&conn)
        .unwrap();
    let epic = hubs.create("First --type epic --release --labels machine:cloud", None);
    let other = hubs.create("Second --type epic --release", None);
    let task = hubs.create("Planner", Some(&epic));
    let branch = hubs.create("Branch", Some(&other));
    let leaf = hubs.create("Nested", Some(&branch));
    let cloud = start_cloud_session(&hubs, &task, "run-ignite-cloud");
    for (root, expected) in [(&epic, &task), (&other, &leaf)] {
        let command = format!("list --ancestor {root}");
        let listed = run(&cloud, &command);
        assert_eq!(listed.exit, Exit::Success, "{}", listed.text);
        assert!(listed.text.contains(expected), "{}", listed.text);
        assert_eq!(listed.json, hubs.fleet(&command).json);
    }
    let file = hubs.dir.join("batch.json");
    let batch = json!({"ops": [
        {"op": "create", "parent": epic, "fields": {"title": "Followup", "labels": ["tier:light"]}},
        {"op": "dep_add", "id": task, "on": "$0"}
    ]});
    std::fs::write(&file, batch.to_string()).unwrap();
    let filed = run(&cloud, &format!("batch {}", file.display()));
    assert_eq!(filed.exit, Exit::Success, "{}", filed.text);
    let check = |exit| {
        let local = crate::plan::check(&hubs.fleet, &epic, &hubs.dir).unwrap();
        let remote = crate::plan::check(&cloud, &epic, &hubs.dir).unwrap();
        assert_eq!(local.exit, exit, "{}", local.text);
        assert_eq!(remote.exit, local.exit);
        assert_eq!(remote.text, local.text);
        assert_eq!(remote.json, local.json);
        remote.text
    };
    let report = check(Exit::Success);
    assert!(report.contains("longest chain  2"));
    assert!(!report.contains("no machine"), "{report}");
    // Both children inherit the pin. Without a configured pool they must both warn.
    Routing::default().publish(&conn).unwrap();
    assert_eq!(
        check(Exit::Success).matches("is pinned to cloud").count(),
        2
    );
    // Simulate an old graph that predates the batch check on external dependencies.
    conn.execute(
        "INSERT INTO edges (src, dst, kind) VALUES (?1, ?2, 'blocks')",
        [&task, &leaf],
    )
    .unwrap();
    assert!(
        check(Exit::CheckFailed).contains(&format!("{task} depends on {leaf} outside epic {epic}"))
    );
    assert!(crate::plan::check(&cloud, &other, &hubs.dir).is_ok());
    assert_eq!(
        cloud.get(&["fleet"], &[]).err().unwrap().message,
        CLOUD_REFUSAL
    );
}
