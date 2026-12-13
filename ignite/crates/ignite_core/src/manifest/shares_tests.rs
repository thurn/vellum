use super::*;
use crate::{config::Config, protocol::hub::RunStage};

fn config() -> Config {
    Config::parse(
        "ignite.toml",
        r#"
[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = ".worktrees"
checks = "checks"
[hub]
url = "http://127.0.0.1:0"
project = "demo"
[gate]
threshold = 0.004
"#,
    )
    .unwrap()
}

fn family(name: &str, stage: &str, minutes: &str) -> String {
    format!(
        r#"[family.{name}]
kind="regression"
adapter="jsonl"
platforms="any"
inputs=["src"]
stage="{stage}"
cpu_minutes={minutes}
list="list {{stage}}"
run="run {{stage}} {{checks}}"
"#
    )
}

fn load(text: &str) -> Manifest {
    Manifest::from_files(&files(&[("checks/ui.toml", text)])).unwrap()
}

#[test]
fn stage_totals_include_dormant_families_even_before_rollout() {
    for (stage, limit) in [("gate", 12), ("candidate", 180), ("nightly", 3600)] {
        let a = family("one", stage, &(limit - 1).to_string());
        let valid = load(&(a.clone() + &family("two", stage, "1")));
        assert!(valid.share_errors(&config()).is_empty());
        let invalid = load(&(a + &family("two", stage, "1.001") + "family_shares_only=true"));
        let errors = invalid.share_errors(&config());
        assert!(
            errors.iter().any(|e| e.contains(stage)
                && e.contains(&format!("{limit}.001"))
                && e.ends_with(&limit.to_string())),
            "{errors:?}"
        );
    }
    for bad in ["0", "-3", "inf", "nan", "0.0001"] {
        assert!(
            Manifest::from_files(&files(&[("checks/f.toml", &family("unit", "gate", bad))]))
                .is_err()
        );
    }
}

#[test]
fn rollout_keeps_legacy_wire_stages_and_restores_system_ties_on_rollback() {
    let mut cfg = config();
    cfg.gate.zero_extra_builds = true;
    cfg.candidate.enabled = true;
    let old = load(SHOTS);
    assert_eq!(old.system_ties().len(), 1);
    let manifest = load(&SHOTS.replace(
        "[family.shots]",
        r#"[family.shots]
stage="nightly"
legacy_stage="gate"
cpu_minutes=30"#,
    ));
    for on in [false, true, false, true] {
        cfg.gate.family_shares = on;
        let mut view = manifest.clone();
        view.select_stage(&cfg, RunStage::TipBefore);
        assert_eq!(view.system_ties().is_empty(), on);
        let f = &view.families["shots"].family;
        assert_eq!(f.scheduled(&cfg), on);
        let wire = serde_json::to_value(f).unwrap();
        assert_eq!(
            wire.get("stage")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("gate"),
            if on { "after-master" } else { "gate" }
        );
    }
}

#[test]
fn only_explicit_cloud_jobs_need_integral_minutes_and_only_while_active() {
    let mut cfg = config();
    cfg.candidate.enabled = true;
    cfg.gate.zero_extra_builds = true;
    let matrix = |minutes| {
        family("matrix", "nightly", minutes)
            + r#"family_shares_only=true
native_tier="scheduled"
schedule_hours=24
schedule_cloud=true"#
    };
    assert!(Manifest::from_files(&files(&[("checks/m.toml", &matrix("1.25"))])).is_err());
    let raw = load(&matrix("120"));
    for on in [false, true, false] {
        cfg.gate.family_shares = on;
        let mut effective = raw.clone();
        effective.select_stage(&cfg, RunStage::TipBefore);
        assert_eq!(effective.families.contains_key("matrix"), on);
        assert_eq!(
            effective.cloud_minutes(&cfg).get("matrix"),
            on.then_some(&120)
        );
    }
}

#[test]
fn an_author_selection_uses_no_gate_share_and_no_automatic_stage() {
    let mut cfg = config();
    cfg.gate.zero_extra_builds = true;
    cfg.candidate.enabled = true;
    cfg.gate.family_shares = true;
    let raw =
        load(&family("unit", "author", "1").replace("cpu_minutes=1", "family_shares_only=true"));
    assert!(raw.share_errors(&cfg).is_empty());
    for stage in [
        RunStage::Agent,
        RunStage::Gate,
        RunStage::TipBefore,
        RunStage::TipAfter,
    ] {
        let mut m = raw.clone();
        m.select_stage(&cfg, stage);
        assert_eq!(m.families.contains_key("unit"), stage == RunStage::Agent);
    }
}
