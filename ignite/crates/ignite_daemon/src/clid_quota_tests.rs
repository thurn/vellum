use std::sync::Arc;

use ignite_core::config::Config;
use ignite_core::fakes::{FakeBuilds, FakeClock, FakeGit, FakeHub, ScriptedLauncher, ScriptedTurn};
use ignite_core::fleet::{FleetNotice, FleetSettings, ProviderSample};
use ignite_core::protocol::hub::MetricsImport;
use ignite_core::traits::{CommandSpec, Launcher, RunResult};
use ignite_hub::auth::Writer;
use ignite_hub::routes::{Request, checks};
use ignite_store::hub::{open_in_memory, provider_usage};
use rusqlite::Connection;

use super::*;
use crate::pool::Pool;

const CONFIG: &str = r#"
    [repository]
    remote = "origin"
    staging = "staging"
    master = "master"
    trees = "trees"
    checks = "checks"
    [hub]
    url = "http://localhost:1"
    project = "test"
    [gate]
    threshold = 0.01
    cap = 10
    [pool.cli.codex]
    program = "test-codex"
    [pool.cli.claude]
    program = "test-claude"
    [pool.models.claude]
    light = "test-sonnet"
    haiku = "test-haiku"
    [pool.cli.claude-api]
    program = "test-api"
    dialect = "claude"
    [pool.cli.claude-b]
    program = "test-claude"
    dialect = "claude"
    env = { TEST_ACCOUNT = "second" }
    [pool.cli.agy-claude]
    program = "test-agy"
    dialect = "agy"
    [pool.models.agy-claude]
    light = "claude-test"
    [pool.cli.agy-gemini]
    program = "test-agy"
    dialect = "agy"
    [pool.models.agy-gemini]
    light = "gemini-test"
    [pool.cloud]
    launcher = "launch-host"
    environment = "test-env"
    repository = "https://example.com/repository"
    launch_tier = "light"
"#;

fn notice(db: &Connection, health: &Health, now: Timestamp) {
    crate::fleet_notice::store(
        &health.pool,
        &FleetNotice {
            holds: provider_usage::held(db, &FleetSettings::default(), now).unwrap(),
            ..FleetNotice::default()
        },
    )
    .unwrap();
}

fn import_usage(db: &mut Connection, ctx: &Context, published: &MetricsImport) {
    let response = checks::handle(
        db,
        &Request {
            method: "POST".to_owned(),
            path: "/metrics/import".to_owned(),
            query: Vec::new(),
            writer: Some(Writer {
                machine: ctx.machine.clone(),
                actor: ctx.machine.as_str().to_owned(),
            }),
            body: serde_json::to_vec(published).unwrap(),
            headers: Vec::new(),
        },
        ctx.clock.now(),
    )
    .unwrap();
    assert_eq!(response.status, 200);
}

fn context() -> (Context, Arc<FakeClock>, Arc<FakeHub>) {
    let now = Timestamp::parse("2026-12-14T22:00:00Z").unwrap();
    let clock = Arc::new(FakeClock::new(now));
    let hub = Arc::new(FakeHub::default());
    let ctx = Context {
        config: Config::parse("ignite.toml", CONFIG).unwrap(),
        repo: "test-repo".into(),
        machine: "m-test".parse().unwrap(),
        clock: clock.clone(),
        hub: hub.clone(),
        git: Arc::new(FakeGit::default()),
        launcher: Arc::new(ScriptedLauncher::default()),
        builds: Arc::new(FakeBuilds::default()),
        session: None,
        tree: None,
    };
    (ctx, clock, hub)
}

fn seed_hold(db: &Connection, provider: &str, now: Timestamp) -> String {
    let reset = now.plus_seconds(86_400.0).to_string();
    provider_usage::record(
        db,
        &ProviderSample {
            provider: provider.to_owned(),
            at: now.plus_seconds(-60.0),
            machine: "m-peer".parse().unwrap(),
            status: "limit".to_owned(),
            label: Some("Weekly · all models".to_owned()),
            percent_used: Some(100.0),
            resets_at: Some(reset.clone()),
            note: None,
        },
    )
    .unwrap();

    reset
}

#[test]
fn a_codex_hold_is_rechecked_and_clears_before_its_recorded_reset() {
    let (ctx, clock, hub) = context();
    let now = ctx.clock.now();
    let pool = Arc::new(Pool::new(ignite_store::local::open_in_memory().unwrap()));
    let health = Health::new(pool.clone(), "test-home".into(), "LAUNCH-HOST".to_owned());
    let peer = Health::new(pool, "test-peer-home".into(), "peer".to_owned());
    assert!(Quota::for_launcher(&peer, &ctx, "codex").is_none());
    let mut quota = Quota::for_launcher(&health, &ctx, "codex").unwrap();
    let mut db = open_in_memory().unwrap();
    seed_hold(&db, "codex", now);

    notice(&db, &health, now);
    assert!(
        quota
            .poll(&health, &ctx, false, |program, _| {
                assert_eq!(program, "test-codex");
                Err(io::Error::other("account unavailable"))
            })
            .is_err()
    );
    assert!(hub.metrics_imports().is_empty());
    clock.advance(59.0);
    quota
        .poll(&health, &ctx, false, |_, _| {
            panic!("only recheck after a minute")
        })
        .unwrap();

    clock.advance(1.0);
    let reset = now.plus_seconds(7.0 * 86_400.0);
    quota
        .poll(&health, &ctx, false, |_, _| {
            Ok(json!({
                "rateLimits": {"limitId": "codex", "primary": {
                    "usedPercent": 100, "windowDurationMins": 10080,
                    "resetsAt": reset.millis() / 1000
                }}
            }))
        })
        .unwrap();
    assert!(hub.metrics_imports().is_empty());

    clock.advance(60.0);
    quota
        .poll(&health, &ctx, false, |_, _| {
            Ok(json!({
                "ordinaryUsageAllowed": true,
                "rateLimitsByLimitId": {
                    "codex": {"primary": {
                        "usedPercent": 0, "windowDurationMins": 10080,
                        "resetsAt": null
                    }},
                    "codex_other": {"primary": {
                        "usedPercent": 100, "windowDurationMins": 10080,
                        "resetsAt": reset.millis() / 1000
                    }}
                }
            }))
        })
        .unwrap();

    let published = hub.metrics_imports();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].rows.len(), 1);
    import_usage(&mut db, &ctx, &published[0]);
    notice(&db, &health, ctx.clock.now());
    assert!(crate::dispatchd::usage_holds(&health.pool, ctx.clock.now()).is_empty());
}

#[test]
fn idle_codex_refreshes_every_minute_while_enabled() {
    let (ctx, clock, hub) = context();
    let pool = Arc::new(Pool::new(ignite_store::local::open_in_memory().unwrap()));
    let health = Health::new(pool, "test-home".into(), "LAUNCH-HOST".to_owned());
    let mut quota = Quota::for_launcher(&health, &ctx, "codex").unwrap();
    let mut notice = FleetNotice::default();
    let read = |_: &str, _: &Path| {
        Ok(json!({
            "rateLimits": {"primary": {"usedPercent": 0, "windowDurationMins": 10080}}
        }))
    };
    quota.poll(&health, &ctx, false, read).unwrap();
    assert_eq!(hub.metrics_imports().len(), 1);
    clock.advance(59.0);
    quota.poll(&health, &ctx, false, read).unwrap();
    assert_eq!(hub.metrics_imports().len(), 1);
    clock.advance(1.0);
    quota.poll(&health, &ctx, false, read).unwrap();
    assert_eq!(hub.metrics_imports().len(), 2);

    notice
        .providers
        .entry("codex".to_owned())
        .or_default()
        .enabled = false;
    crate::fleet_notice::store(&health.pool, &notice).unwrap();
    clock.advance(60.0);
    quota
        .poll(&health, &ctx, true, |_, _| panic!("disabled"))
        .unwrap();
    notice.providers.get_mut("codex").unwrap().enabled = true;
    crate::fleet_notice::store(&health.pool, &notice).unwrap();
    quota.poll(&health, &ctx, false, read).unwrap();
    assert_eq!(hub.metrics_imports().len(), 3);
}

#[test]
fn the_quota_request_reads_the_account_without_starting_a_turn() {
    let answers = br#"{"id":1,"result":{"userAgent":"codex"}}
{"method":"account/updated","params":{}}
{"id":2,"result":{"rateLimits":{"limitId":"codex","primary":{"usedPercent":5,"windowDurationMins":300,"resetsAt":1797892399}}}}
"#;
    let mut requests = Vec::new();
    let result = exchange(&mut requests, &answers[..]).unwrap();
    let methods: Vec<_> = requests
        .lines()
        .map(|line| serde_json::from_str::<Value>(&line.unwrap()).unwrap()["method"].clone())
        .collect();
    assert_eq!(
        methods,
        ["initialize", "initialized", "account/rateLimits/read"].map(Value::from)
    );
    assert_eq!(read_account_usage(&result)[0].window, "five_hour");

    let mut blocked = result;
    blocked["ordinaryUsageAllowed"] = json!(false);
    assert!(read_account_usage(&blocked).is_empty());
}

/// A probe reads its supervisor's file. Advance the clock before returning it to distinguish
/// the reading time from the time the turn finished.
struct ProbeLauncher {
    scripted: ScriptedLauncher,
    clock: Arc<FakeClock>,
}

impl Launcher for ProbeLauncher {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let result = self.scripted.run(spec);
        let output = spec.cwd.join("output.log");
        std::fs::write(&output, self.scripted.output(&result.output).unwrap()).unwrap();
        self.clock.advance(5.0);
        RunResult { output, ..result }
    }
}

fn claude_turn(reset: &str, used: f64, refused: bool) -> ScriptedTurn {
    let status = if refused { "rejected" } else { "allowed" };
    let windows = json!({
        "seven_day": {"utilization": used, "resetsAt": reset, "status": status},
        "five_hour": {"utilization": 0.25, "status": "allowed"}
    });
    ScriptedTurn {
        lines: vec![
            json!({"type": "rate_limit_event", "rate_limit_info": {"unifiedWindows": windows}})
                .to_string(),
            json!({"type": "result", "subtype": "success", "is_error": refused}).to_string(),
        ],
        exit: Some(i32::from(refused)),
        hung: false,
    }
}

/// A cloud session reports no usage, so an account with one open is read although nothing holds it.
#[test]
fn an_account_with_open_cloud_sessions_is_read_every_five_minutes() {
    let (mut ctx, clock, hub) = context();
    let launcher = Arc::new(ProbeLauncher {
        scripted: ScriptedLauncher::default(),
        clock: clock.clone(),
    });
    ctx.launcher = launcher.clone();
    let pool = Arc::new(Pool::new(ignite_store::local::open_in_memory().unwrap()));
    let home = ignite_core::test_files::temp_dir()
        .join(format!("ignite-quota-cloud-{}", std::process::id()));
    let health = Health::new(pool, home.clone(), "launch-host".to_owned());
    let mut quota = Quota::for_launcher(&health, &ctx, "claude-b").unwrap();
    let now = ctx.clock.now();
    let reset = now.plus_seconds(86_400.0).to_string();

    quota.tick(&health, &ctx, false).unwrap();
    assert!(launcher.scripted.runs().is_empty());
    launcher.scripted.push(claude_turn(&reset, 0.5, false));
    quota.tick(&health, &ctx, true).unwrap();
    clock.set(now.plus_seconds(299.0));
    quota.tick(&health, &ctx, true).unwrap();
    let runs = launcher.scripted.runs();
    assert_eq!(runs.len(), 1);
    let account = ("TEST_ACCOUNT".to_owned(), "second".to_owned());
    assert!(runs[0].env.contains(&account), "{:?}", runs[0].env);
    let imports = hub.metrics_imports();
    assert_eq!(imports[0].rows[0]["provider"], "claude-b");
    clock.set(now.plus_seconds(300.0));
    launcher.scripted.push(claude_turn(&reset, 0.6, false));
    quota.tick(&health, &ctx, true).unwrap();
    assert_eq!(launcher.scripted.runs().len(), 2);
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn claude_rechecks_a_held_plan_until_usage_falls_with_the_same_reset() {
    let (mut ctx, clock, hub) = context();
    let launcher = Arc::new(ProbeLauncher {
        scripted: ScriptedLauncher::default(),
        clock: clock.clone(),
    });
    ctx.launcher = launcher.clone();
    let pool = Arc::new(Pool::new(ignite_store::local::open_in_memory().unwrap()));
    let home =
        ignite_core::test_files::temp_dir().join(format!("ignite-quota-{}", std::process::id()));
    let peer = Health::new(pool.clone(), home.clone(), "peer".to_owned());
    assert!(Quota::for_launcher(&peer, &ctx, "claude").is_none());
    let health = Health::new(pool, home.clone(), "launch-host".to_owned());
    assert!(Quota::for_launcher(&health, &ctx, "claude-api").is_none());
    let second = Quota::for_launcher(&health, &ctx, "claude-b").unwrap();
    assert_eq!(second.loop_name, "ignite-claude-b-quota");
    let mut quota = Quota::for_launcher(&health, &ctx, "claude").unwrap();
    let mut db = open_in_memory().unwrap();
    let now = ctx.clock.now();
    let reset = seed_hold(&db, "claude", now);

    quota.tick(&health, &ctx, false).unwrap();
    assert!(launcher.scripted.runs().is_empty());
    notice(&db, &health, now);

    // A refusal still reports both windows. It must not add a synthetic limit or a CLI hold.
    launcher.scripted.push(claude_turn(&reset, 1.0, true));
    quota.tick(&health, &ctx, false).unwrap();
    let runs = launcher.scripted.runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].args[0], "test-claude");
    assert!(runs[0].args.iter().any(|arg| arg == "test-haiku"));
    assert_eq!(runs[0].args.last().unwrap(), super::super::PROBE_PROMPT);
    assert!(health.holds().is_empty());
    assert!(hub.justiciar_reports().is_empty());
    let imports = hub.metrics_imports();
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].rows.len(), 2);
    import_usage(&mut db, &ctx, &imports[0]);
    let weekly = provider_usage::latest(&db)
        .unwrap()
        .into_iter()
        .find(|s| s.label.as_deref() == Some("Weekly · all models"))
        .unwrap();
    assert_eq!(weekly.at, now);
    assert_eq!(weekly.note.as_deref(), Some("CLI status rejected"));
    assert_eq!(weekly.status, "ok");
    notice(&db, &health, ctx.clock.now());

    clock.set(now.plus_seconds(299.0));
    quota.tick(&health, &ctx, false).unwrap();
    assert_eq!(launcher.scripted.runs().len(), 1);
    clock.advance(1.0);
    launcher.scripted.push(claude_turn(&reset, 0.995, false));
    quota.tick(&health, &ctx, false).unwrap();
    import_usage(&mut db, &ctx, &hub.metrics_imports()[1]);
    notice(&db, &health, ctx.clock.now());
    let holds = crate::dispatchd::usage_holds(&health.pool, ctx.clock.now());
    assert!((holds["claude"][0].percent_used - 99.5).abs() < 0.01);
    assert_eq!(
        holds["claude"][0].resets_at.as_deref(),
        Some(reset.as_str())
    );

    clock.set(now.plus_seconds(600.0));
    launcher.scripted.push(claude_turn(&reset, 0.01, false));
    quota.tick(&health, &ctx, false).unwrap();
    import_usage(&mut db, &ctx, &hub.metrics_imports()[2]);
    notice(&db, &health, ctx.clock.now());
    assert!(crate::dispatchd::usage_holds(&health.pool, ctx.clock.now()).is_empty());
    clock.advance(300.0);
    quota.tick(&health, &ctx, false).unwrap();
    assert_eq!(launcher.scripted.runs().len(), 3);
    std::fs::remove_dir_all(home).unwrap();
}

/// A held provider runs no turn, so only the timer can see Google reset the plan early. The
/// reset time stays the same and only the remaining share changes.
#[test]
fn an_early_agy_reset_ends_the_hold_within_a_minute() {
    let (ctx, clock, hub) = context();
    let launcher = Arc::new(ProbeLauncher {
        scripted: ScriptedLauncher::default(),
        clock: clock.clone(),
    });
    let pool = Arc::new(Pool::new(ignite_store::local::open_in_memory().unwrap()));
    let home = ignite_core::test_files::temp_dir()
        .join(format!("ignite-quota-agy-{}", std::process::id()));
    let peer = Health::new(pool.clone(), home.clone(), "peer".to_owned());
    assert!(Quota::for_launcher(&peer, &ctx, "agy-claude").is_none());
    // Only the probe launcher, which never waits for cores, knows the usage command's reply.
    let health = Health::new(pool, home.clone(), "launch-host".to_owned())
        .with_probe_launcher(launcher.clone());
    assert!(Quota::for_launcher(&health, &ctx, "agy-gemini").is_none());
    let mut quota = Quota::for_launcher(&health, &ctx, "agy-claude").unwrap();
    let mut db = open_in_memory().unwrap();
    let now = ctx.clock.now();
    let reset = seed_hold(&db, "agy-gemini", now);
    seed_hold(&db, "agy-claude", now);
    notice(&db, &health, now);
    let usage = |gemini: f64| {
        let group = |name: &str, remaining: f64| {
            json!({"name": name, "buckets": [
                {"window": "weekly", "remaining_fraction": remaining, "reset_time": reset}
            ]})
        };
        ScriptedTurn::clean(vec![
            json!({"status": "SUCCESS", "command": {"name": "usage", "data": {"groups": [
                group("Gemini Models", gemini),
                group("Claude and GPT models", 0.0),
            ]}}})
            .to_string(),
        ])
    };

    // A plan that is still used up keeps the sample that recorded its limit.
    launcher.scripted.push(usage(0.0));
    quota.tick(&health, &ctx, false).unwrap();
    assert!(hub.metrics_imports().is_empty());
    clock.set(now.plus_seconds(59.0));
    quota.tick(&health, &ctx, false).unwrap();
    assert_eq!(launcher.scripted.runs().len(), 1);

    clock.set(now.plus_seconds(60.0));
    launcher.scripted.push(usage(1.0));
    quota.tick(&health, &ctx, false).unwrap();
    for published in hub.metrics_imports() {
        import_usage(&mut db, &ctx, &published);
    }
    notice(&db, &health, ctx.clock.now());
    let holds = crate::dispatchd::usage_holds(&health.pool, ctx.clock.now());
    assert_eq!(holds.keys().collect::<Vec<_>>(), ["agy-claude"]);

    // With every provider of the executable switched off, nothing is read.
    let mut off = FleetNotice::default();
    for name in ["agy-claude", "agy-gemini"] {
        off.providers.entry(name.to_owned()).or_default().enabled = false;
    }
    crate::fleet_notice::store(&health.pool, &off).unwrap();
    clock.advance(60.0);
    quota.tick(&health, &ctx, false).unwrap();
    assert_eq!(launcher.scripted.runs().len(), 2);
    std::fs::remove_dir_all(home).unwrap();
}
