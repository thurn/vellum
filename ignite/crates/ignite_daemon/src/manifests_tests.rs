use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignite_core::capacity::Derived;
use ignite_core::fakes::{FakeBuilds, FakeClock};
use ignite_core::time::Timestamp;
use ignite_store::local::open_in_memory;

use super::*;
use crate::trees::TreeConfig;

const CONFIG: &str = r#"
[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = "trees"
checks = "tools/checks"
[hub]
url = "http://localhost:1"
project = "test"
[gate]
threshold = 0.004
cap = 400
[machine.local]
ticket_trees = 1
landing_trees = 1
"#;

/// A product named `name` that writes `out` and whose inputs name a workspace package, so it is
/// also prebuilt.
fn product(name: &str, out: &str) -> String {
    format!(
        "[product.{name}]\nbuild = \"make {name}\"\ninputs = [\"crate:{name}\"]\noutputs = \
         [\"{out}\"]\n"
    )
}

fn write_manifest(repo: &Path, text: &str) {
    let dir = repo.join("tools/checks");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("products.toml"), text).unwrap();
}

/// A reload over a main checkout at `repo`, holding the manifests found there now.
fn reload_at(repo: &Path) -> (Reload, TreeConfig) {
    let config = Config::parse("ignite.toml", CONFIG).unwrap();
    let manifest = crate::main::read_manifest(repo, &config).unwrap();
    let tree_config = TreeConfig::new(
        repo,
        &config,
        &Derived {
            express_cores: 2,
            tip_build_cores: 2,
            floor: ignite_core::capacity::Floor::default(),
            landing_trees: 2,
            worker_ceiling: 4,
        },
        &manifest,
    );
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let trees = Trees::new(
        tree_config.clone(),
        open_in_memory().unwrap(),
        clock,
        Arc::new(FakeBuilds::default()),
    );
    let reload = Reload {
        repo: repo.to_path_buf(),
        config,
        manifest: manifest.into(),
        trees,
    };
    (reload, tree_config)
}

fn scratch(name: &str) -> PathBuf {
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-manifests-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A product added to the main checkout's manifests reaches the build manager's and the idle
/// work's manifests and the trees' keep and prebuild lists without a restart; reading the same
/// manifests again changes nothing.
#[test]
fn a_product_added_to_the_main_checkout_is_read_without_a_restart() {
    let repo = scratch("added");
    write_manifest(&repo, &product("first", "first/target"));
    let (reload, tree_config) = reload_at(&repo);
    let held_by_builds = reload.manifest.clone();
    assert_eq!(*tree_config.keep.get(), ["first/target"]);

    write_manifest(
        &repo,
        &format!(
            "{}\n{}",
            product("first", "first/target"),
            product("second", "second/out")
        ),
    );
    assert_eq!(reload.run(), Ok(true));

    assert!(held_by_builds.get().products.contains_key("second"));
    assert_eq!(*tree_config.keep.get(), ["first/target", "second/out"]);
    assert_eq!(*tree_config.prebuild.get(), ["first", "second"]);
    assert_eq!(reload.run(), Ok(false));
    let _ = std::fs::remove_dir_all(&repo);
}

/// Manifests that cannot be parsed, such as a checkout halfway through a merge, leave the held
/// ones in place.
#[test]
fn manifests_that_do_not_parse_leave_the_held_ones() {
    let repo = scratch("broken");
    write_manifest(&repo, &product("first", "first/target"));
    let (reload, tree_config) = reload_at(&repo);

    write_manifest(&repo, "[product.first\n");
    assert!(reload.run().is_err());

    assert!(reload.manifest.get().products.contains_key("first"));
    assert_eq!(*tree_config.keep.get(), ["first/target"]);
    let _ = std::fs::remove_dir_all(&repo);
}

fn git(repo: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// When the cached staging commit lists other families for the machine than the main checkout
/// does, the heartbeat reports staging's, the commit the hub reads declarations from.
#[test]
fn machine_families_come_from_the_staging_commit_not_the_checkout() {
    let repo = scratch("families");
    let config = |families: &str| format!("{CONFIG}families = [{families}]\n");
    git(&repo, &["init", "-q"]);
    std::fs::write(repo.join("ignite.toml"), config("\"native-app\"")).unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "staging"]);
    git(
        &repo,
        &["update-ref", "refs/remotes/origin/staging", "HEAD"],
    );
    // The checkout (master) is behind: it lacks the family.
    std::fs::write(repo.join("ignite.toml"), config("")).unwrap();
    let parsed = Config::parse("ignite.toml", CONFIG).unwrap();

    assert_eq!(machine_families(&repo, "local"), Ok(Some(Some(Vec::new()))));
    assert_eq!(
        dispatch_machine_families(&repo, &parsed.repository, "local"),
        Ok(Some(Some(vec!["native-app".to_owned()])))
    );
    // With no cached tip at all, the checkout answers.
    git(&repo, &["update-ref", "-d", "refs/remotes/origin/staging"]);
    assert_eq!(
        dispatch_machine_families(&repo, &parsed.repository, "local"),
        Ok(Some(Some(Vec::new())))
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn dispatch_refresh_publishes_config_only_activation_and_rollback() {
    let repo = scratch("candidate-policy");
    git(&repo, &["init", "-q"]);
    write_manifest(
        &repo,
        r#"
[family.boundary]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = []
list = "list"
run = "run {checks}"
inputs = ["ui/**"]
builds = true
zero_extra_builds_only = true
"#,
    );
    let mut publisher = DispatchManifest {
        repo: repo.clone(),
        repository: Config::parse("ignite.toml", CONFIG).unwrap().repository,
        published: None,
    };
    let hub = ignite_store::hub::open_in_memory().unwrap();
    for enabled in [false, true, false, true] {
        let text = format!(
            "{CONFIG}\n[candidate]\nenabled = {enabled}\ncanonical_hosts.linux = \"local\"\n[rules]\nauto_freeze = false\n"
        );
        let text = text.replace("[gate]", &format!("[gate]\nzero_extra_builds = {enabled}"))
            + "rollback_protected = [\"old\"]\n";
        let text = format!("{text}\n[pool]\nadaptive_dispatch = {enabled}\n");
        std::fs::write(repo.join("ignite.toml"), text).unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "configuration"]);
        git(
            &repo,
            &["update-ref", "refs/remotes/origin/staging", "HEAD"],
        );
        std::fs::write(repo.join("ignite.toml"), CONFIG).unwrap();
        publisher.refresh(&hub).unwrap();
        let policy = ignite_store::hub::candidate_round::status(&hub)
            .unwrap()
            .unwrap()
            .policy;
        assert_eq!(
            ignite_hub::routes::dispatch::adaptive::enabled(&hub).unwrap(),
            enabled
        );
        assert_eq!(policy.candidate.enabled, enabled);
        assert_eq!(policy.auto_freeze, !enabled);
        assert_eq!(policy.builds.contains("boundary"), enabled);
        let names = policy.protected.unwrap();
        assert_eq!(names.contains("old"), !enabled);
        assert!(names.contains("source"));
    }
    let _ = std::fs::remove_dir_all(&repo);
}

const SCHEDULED: &str = r#"
[family.smoke]
kind = "regression"
adapter = "jsonl"
platforms = ["linux"]
list = "list"
run = "run {checks}"
inputs = ["src"]
builds = true
stage = "nightly"
legacy_stage = "gate"
cpu_minutes = 1
native_tier = "scheduled"

[family.matrix]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list {stage}"
run = "run {checks}"
inputs = ["src"]
stage = "nightly"
family_shares_only = true
cpu_minutes = 120
native_tier = "scheduled"
schedule_hours = 24
schedule_cloud = true
"#;

fn commit_schedule(repo: &Path, enabled: bool) {
    let text = CONFIG.replace(
        "[gate]",
        &format!("[gate]\nzero_extra_builds = {enabled}\nfamily_shares = true"),
    );
    let text = format!(
        r#"{text}
os = "linux"
[candidate]
enabled = true
canonical_hosts.linux = "local"
[rules]
auto_freeze = false
rollback_protected = ["old"]
[audits]
persistent_percent = 2.0
differential_families = ["random"]
"#
    );
    std::fs::write(repo.join("ignite.toml"), text).unwrap();
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", "schedule"]);
    git(repo, &["update-ref", "refs/remotes/origin/staging", "HEAD"]);
}

#[test]
fn audit_debt_keeps_family_shares_and_master_schedules_intact() {
    use ignite_core::config::Os;
    use ignite_core::explore::AuditRequest;
    use ignite_store::hub::{audits, candidate_round, tip_coverage::native};

    let repo = scratch("scheduled");
    git(&repo, &["init", "-q"]);
    write_manifest(&repo, SCHEDULED);
    commit_schedule(&repo, true);
    let mut publisher = DispatchManifest {
        repo: repo.clone(),
        repository: Config::parse("ignite.toml", CONFIG).unwrap().repository,
        published: None,
    };
    let mut hub = ignite_store::hub::open_in_memory().unwrap();
    let now = Timestamp::EPOCH;
    publisher.refresh_at(&hub, now).unwrap();
    let initial = native::active(&hub).unwrap();
    assert_eq!(initial.len(), 2);
    let policy = |db: &rusqlite::Connection| candidate_round::policy(db).unwrap().unwrap();
    // Fresh activation before any audit poll still keeps the configured family shares.
    let healthy = policy(&hub);
    assert!(healthy.family_shares);
    assert!(!healthy.builds.contains("smoke"));
    assert_eq!(healthy.matrix_minutes["matrix"], 120);

    let master = publisher.published.clone().unwrap();
    hub.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES(?1,?1,?2)",
        rusqlite::params![master.as_str(), now.to_string()],
    )
    .unwrap();
    let poll = AuditRequest::Poll {
        master,
        os: Os::Linux,
        cores: 10,
        available: vec!["random".into()],
    };
    assert!(audits::work(&mut hub, "host", &poll, now).unwrap().healthy);
    let later = now.plus_seconds(25. * 3600.);
    // Only `host` polls after 25h so the fleet balance is overdue.
    let debt = audits::work(&mut hub, "host", &poll, later).unwrap();
    assert!(debt.overdue && !debt.healthy);
    assert_eq!(audits::health(&hub, later).unwrap(), (false, true));
    publisher.refresh_at(&hub, later).unwrap();
    // Audit debt must not demote family shares or restore legacy gate protections.
    assert_eq!(policy(&hub), healthy);
    assert_eq!(native::active(&hub).unwrap(), initial);

    // An explicit rollback in `ignite.toml` (`zero_extra_builds = false`) still restores legacy mode.
    commit_schedule(&repo, false);
    publisher.refresh_at(&hub, later).unwrap();
    let rollback = policy(&hub);
    assert!(rollback.candidate.enabled && rollback.builds.contains("smoke"));
    assert!(!rollback.family_shares);
    assert!(rollback.protected.unwrap().contains("old"));
    assert!(rollback.matrix_minutes.is_empty());
    assert!(native::active(&hub).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn dispatch_retries_the_same_rollback_commit_after_the_last_train_poll() {
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::{
        Command,
        train::{Action, Request, VERSION},
    };
    use ignite_store::hub::{candidate_round, train};

    let repo = scratch("rollback");
    git(&repo, &["init", "-q"]);
    write_manifest(&repo, &product("tool", "out"));
    let mut publisher = DispatchManifest {
        repo: repo.clone(),
        repository: Config::parse("ignite.toml", CONFIG).unwrap().repository,
        published: None,
    };
    let mut db = ignite_store::hub::open_in_memory().unwrap();
    let now = Timestamp::EPOCH;
    let machine = "m-a".parse().unwrap();
    db.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen,train_version)
       VALUES ('m-a','local','linux',8,8192,'test',?1,?2)",
        rusqlite::params![now.to_string(), VERSION],
    )
    .unwrap();
    let commit = |text: &str| {
        std::fs::write(repo.join("ignite.toml"), text).unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "configuration"]);
        git(
            &repo,
            &["update-ref", "refs/remotes/origin/staging", "HEAD"],
        );
    };
    let config = CONFIG.replace("[repository]", "[repository]\ntrain='refs/builds/check'");
    commit(&format!(
        "{config}\nos='linux'\n[candidate]\nenabled=true\n[train]\nenabled=true"
    ));
    publisher.refresh_at(&db, now).unwrap();
    let cut = Commit::new("bbbb").unwrap();
    candidate_round::accept(&db, &cut, now, false).unwrap();
    let poll = Command::Train(Box::new(Request {
        version: VERSION,
        action: Action::Poll {
            master: Commit::new("aaaa").unwrap(),
            staging: cut.clone(),
            history: vec![cut],
            platform: Os::Linux,
            remote: None,
        },
    }));
    candidate_round::apply_by(&mut db, &machine, &poll, now).unwrap();
    assert!(train::status(&db).unwrap().active.is_some());
    commit(CONFIG);
    publisher.refresh_at(&db, now).unwrap();
    assert!(candidate_round::train_enabled(&db).unwrap());
    candidate_round::apply_by(&mut db, &machine, &poll, now).unwrap();
    assert!(train::status(&db).unwrap().active.is_none());
    publisher.refresh_at(&db, now).unwrap();
    assert!(!candidate_round::enabled(&db).unwrap());
    assert!(candidate_round::apply_by(&mut db, &machine, &poll, now).is_err());
    let _ = std::fs::remove_dir_all(repo);
}

/// One lost answer made a cloud landing list every family for an hour. An answer that says the
/// audits are in debt is believed at once.
#[test]
fn a_lost_audit_answer_is_asked_for_again_and_a_bad_one_is_not() {
    use ignite_core::explore::AuditReply;
    use std::cell::Cell;

    let healthy = AuditReply {
        healthy: true,
        enabled: true,
        ..AuditReply::default()
    };
    let asked = Cell::new(0);
    let answer = |failures: u32, reply: &AuditReply| {
        asked.set(0);
        super::confirmed(|| {
            asked.set(asked.get() + 1);
            if asked.get() <= failures {
                Err(ignite_core::traits::Error::Unreachable("lost".to_owned()))
            } else {
                Ok(reply.clone())
            }
        })
    };
    assert!(answer(2, &healthy));
    assert_eq!(asked.get(), 3);
    assert!(!answer(3, &healthy));
    let debt = AuditReply {
        overdue: true,
        ..healthy.clone()
    };
    assert!(!answer(0, &debt));
    assert_eq!(asked.get(), 1);
}

/// An overdue or unhealthy `AuditRequest::Health` response must not clear `zero_extra_builds`
/// or `family_shares`, so scoped gate families stay on `--stage gate` (preserving
/// `gate_list_paths`) and candidate families stay on `Stage::Tip` instead of demoting into
/// `--stage legacy` / `Stage::Gate`.
#[test]
fn overdue_audit_health_does_not_demote_landing_gate_into_legacy_stage() {
    use ignite_core::explore::AuditReply;
    use ignite_core::fakes::{FakeBuilds, FakeClock, FakeGit, FakeHub, FakeLauncher};
    use ignite_core::ids::MachineId;
    use ignite_core::manifest::{Manifest, Stage};
    use ignite_core::protocol::hub::RunStage;
    use std::sync::Arc;

    let text = CONFIG.replace(
        "[gate]",
        "[gate]\nzero_extra_builds = true\nfamily_shares = true",
    ) + r#"
[candidate]
enabled = true
[rules]
rollback_protected = ["old"]
[audits]
persistent_percent = 2.0
differential_families = ["random"]
"#;
    let config = Config::parse("ignite.toml", &text).unwrap();
    let tip = Commit::new("b".repeat(40)).unwrap();
    let git = Arc::new(FakeGit::default());
    git.set_tip("staging", tip.clone());
    git.set_file(&tip, "ignite.toml", &text);
    let hub = Arc::new(FakeHub::default());
    hub.script_audit_work(AuditReply {
        enabled: true,
        healthy: false,
        overdue: true,
        ..AuditReply::default()
    });
    let mut ctx = crate::server::Context {
        config,
        machine: MachineId::new("m-1").unwrap(),
        session: None,
        repo: PathBuf::from("/repo"),
        tree: None,
        clock: Arc::new(FakeClock::new(Timestamp::EPOCH)),
        git,
        builds: Arc::new(FakeBuilds::default()),
        hub,
        launcher: Arc::new(FakeLauncher::default()),
    };

    super::refresh_tip_policy(&mut ctx);
    assert!(ctx.config.gate.zero_extra_builds);
    assert!(ctx.config.family_shares());
    assert!(!ctx.config.rules.protected.iter().any(|name| name == "old"));

    let mut manifest = Manifest::from_files(&[(
        PathBuf::from("checks.toml"),
        r#"
[family.scoped-gate]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list --stage {stage}"
run = "run {checks}"
inputs = ["src/**"]
gate_list_paths = ["src/**"]
stage = "gate"

[family.cand-only]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list --stage {stage}"
run = "run {checks}"
inputs = ["ui/**"]
stage = "candidate"
legacy_stage = "gate"
"#
        .to_owned(),
    )])
    .unwrap();
    manifest.select_stage(&ctx.config, RunStage::Gate);
    let scoped = &manifest.families["scoped-gate"].family;
    assert_eq!(scoped.list.as_deref(), Some("list --stage gate"));
    assert_eq!(scoped.gate_list_paths, vec!["src/**"]);
    let cand = &manifest.families["cand-only"].family;
    assert_eq!(cand.stage, Stage::Tip);
    assert_eq!(cand.list.as_deref(), Some("list --stage gate"));
}
