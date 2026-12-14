use std::sync::Arc;

use ignite_core::config::Config;
use ignite_core::fakes::{FakeBuilds, FakeClock, FakeGit, FakeHub, ScriptedLauncher};
use ignite_core::fleet::{FleetNotice, FleetSettings, ProviderSample};
use ignite_core::protocol::hub::MetricsImport;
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

#[test]
fn a_codex_hold_is_rechecked_and_clears_before_its_recorded_reset() {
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
    let pool = Arc::new(Pool::new(ignite_store::local::open_in_memory().unwrap()));
    let health = Health::new(pool.clone(), "test-home".into(), "LAUNCH-HOST".to_owned());
    let peer = Health::new(pool, "test-peer-home".into(), "peer".to_owned());
    assert!(CodexQuota::for_launcher(&peer, &ctx).is_none());
    let mut quota = CodexQuota::for_launcher(&health, &ctx).unwrap();
    let mut db = open_in_memory().unwrap();
    provider_usage::record(
        &db,
        &ProviderSample {
            provider: PROVIDER.to_owned(),
            at: now.plus_seconds(-60.0),
            machine: "m-peer".parse().unwrap(),
            status: "limit".to_owned(),
            label: Some("Weekly · all models".to_owned()),
            percent_used: Some(100.0),
            resets_at: Some(now.plus_seconds(86_400.0).to_string()),
            note: None,
        },
    )
    .unwrap();

    quota
        .poll(&health, &ctx, |_, _| panic!("no hold yet"))
        .unwrap();
    notice(&db, &health, now);
    assert!(
        quota
            .poll(&health, &ctx, |program, _| {
                assert_eq!(program, "test-codex");
                Err(io::Error::other("account unavailable"))
            })
            .is_err()
    );
    assert!(hub.metrics_imports().is_empty());
    clock.advance(299.0);
    quota
        .poll(&health, &ctx, |_, _| {
            panic!("only recheck after five minutes")
        })
        .unwrap();

    clock.advance(1.0);
    let reset = now.plus_seconds(7.0 * 86_400.0);
    quota
        .poll(&health, &ctx, |_, _| {
            Ok(json!({
                "rateLimits": {"limitId": "codex", "primary": {
                    "usedPercent": 100, "windowDurationMins": 10080,
                    "resetsAt": reset.millis() / 1000
                }}
            }))
        })
        .unwrap();
    assert!(hub.metrics_imports().is_empty());

    clock.advance(300.0);
    quota
        .poll(&health, &ctx, |_, _| {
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
    clock.advance(300.0);
    quota
        .poll(&health, &ctx, |_, _| panic!("hold cleared"))
        .unwrap();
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
