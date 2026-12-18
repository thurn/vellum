//! The repository protects generated recording references on the original
//! gate. The replacement gate checks them separately and keeps the original
//! protection available for a rollback or an audit suspension.

use super::{Config, Rules};

const RECORDINGS: &str = "recording-references";

/// The release train ships every six hours, so the automatic freeze waits for two missed trains.
const TRAIN_FREEZE_AFTER_HOURS: f64 = 12.0;

#[derive(Clone, Copy)]
enum Policy {
    Original,
    Active,
    Restored,
}

fn check(config: &Config, policy: Policy) {
    let mut protected = [
        "native-app",
        "native-ios",
        "native-android",
        "clippy",
        "pyre",
        "source",
        "oracle",
        "oracle-generated",
        "client-clippy",
        "ignite-lint",
        "ignite-clippy",
        "rust-format",
        "client-format",
        "black",
    ]
    .map(str::to_owned)
    .to_vec();
    let original = matches!(policy, Policy::Original);
    let active = matches!(policy, Policy::Active);
    if !active {
        protected.push(RECORDINGS.to_owned());
    }
    // The old file names the family in the middle of the list. On rollback,
    // the reader appends it. Sorting still detects a duplicate or omission.
    let mut actual = config.rules.clone();
    actual.protected.sort_unstable();
    protected.sort_unstable();
    assert_eq!(config.gate.zero_extra_builds, active);
    assert_eq!(
        actual,
        Rules {
            auto_freeze: config.rules.auto_freeze,
            freeze_after_hours: TRAIN_FREEZE_AFTER_HOURS,
            protected,
            rollback_protected: if original {
                vec![]
            } else {
                vec![RECORDINGS.to_owned()]
            },
            budgets: ["counts", "client-frame-counts"].map(str::to_owned).into(),
            adequacy: vec![
                "rust:vellum_cards::mutation::every_mutant_of_a_card_is_killed_by_its_scenarios"
                    .to_owned(),
            ],
            defer_unproven: true,
            report_only: ["tier-gap", "efficiency"].map(str::to_owned).into(),
        }
    );
}

pub(super) fn repository_policies(text: &str, config: &Config) {
    let mut settings: toml::Table = toml::from_str(text).unwrap();
    let rules = settings.get_mut("rules").unwrap().as_table_mut().unwrap();
    if !rules.contains_key("rollback_protected") {
        check(config, Policy::Original);
        // Exercise activation even before the new repository file arrives.
        let entries = rules.get_mut("protected").unwrap().as_array_mut().unwrap();
        entries.retain(|name| name.as_str() != Some(RECORDINGS));
        rules.insert("rollback_protected".into(), vec![RECORDINGS].into());
    } else if config.gate.zero_extra_builds {
        check(config, Policy::Active);
    } else {
        check(config, Policy::Restored);
    }

    let parse = |enabled: bool| {
        let mut file = settings.clone();
        file.get_mut("gate")
            .unwrap()
            .as_table_mut()
            .unwrap()
            .insert("zero_extra_builds".into(), enabled.into());
        Config::parse("ignite.toml", &toml::to_string(&file).unwrap()).unwrap()
    };
    let mut active = parse(true);
    check(&active, Policy::Active);
    let restored = parse(false);
    check(&restored, Policy::Restored);
    active.restore_legacy_gate();
    check(&active, Policy::Restored);
    assert_eq!(active.rules, restored.rules);
}
