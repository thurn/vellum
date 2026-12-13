use super::*;

#[test]
fn a_trees_root_from_another_system_falls_back_to_the_default() {
    let fallback = std::path::Path::new("/repo/.worktrees");
    let windows = TreeSettings {
        trees_root: Some(r"E:\trees".to_owned()),
        ..TreeSettings::default()
    };
    assert_eq!(windows.root_on(fallback, Some(Os::Linux)), fallback);
    assert_eq!(
        windows.root_on(fallback, Some(Os::Windows)),
        std::path::PathBuf::from(r"E:\trees")
    );
    let unix = TreeSettings {
        trees_root: Some("/srv/trees".to_owned()),
        ..TreeSettings::default()
    };
    assert_eq!(
        unix.root_on(fallback, Some(Os::Linux)),
        std::path::PathBuf::from("/srv/trees")
    );
    assert_eq!(unix.root_on(fallback, Some(Os::Windows)), fallback);
    assert_eq!(
        TreeSettings::default().root_on(fallback, Some(Os::Linux)),
        fallback
    );
}

#[test]
fn missing_entries_use_fleet_defaults() {
    let settings = FleetSettings::default();
    assert_eq!(settings.version, 0);
    assert_eq!(settings.machine("host").state, MachineState::Active);
    assert!(settings.provider("agent").enabled);
    assert_eq!(settings.provider("agent").share, 0);
    assert_eq!(settings.provider("agent").stop_percent, 99);
}

#[test]
fn provider_limits_include_their_boundaries() {
    for (share, stop_percent, five_hour_stop_percent, valid) in [
        (0, 1, None, true),
        (1_000, 100, Some(1), true),
        (0, 99, Some(100), true),
        (1_001, 99, None, false),
        (0, 0, None, false),
        (0, 101, None, false),
        (0, 99, Some(0), false),
        (0, 99, Some(101), false),
    ] {
        let settings = FleetSettings {
            providers: BTreeMap::from([(
                "agent".to_owned(),
                ProviderSetting {
                    enabled: false,
                    share,
                    stop_percent,
                    five_hour_stop_percent,
                    ..ProviderSetting::default()
                },
            )]),
            ..FleetSettings::default()
        };
        assert_eq!(settings.validate().is_ok(), valid, "{settings:?}");
    }
}

#[test]
fn the_cloud_policy_defaults_to_off_with_one_session_and_older_rows_decode() {
    // A row stored before the cloud policy existed.
    let old: FleetSettings =
        serde_json::from_str(r#"{"version":7,"machines":{},"providers":{}}"#).unwrap();
    assert_eq!(old.cloud, None);
    assert_eq!(
        old.cloud(),
        CloudPolicy {
            enabled: false,
            max_sessions: 1,
            codex_sessions: 0,
        }
    );
    let partial: FleetSettings = serde_json::from_str(
        r#"{"version":7,"machines":{},"providers":{},"cloud":{"enabled":true,"max_sessions":2}}"#,
    )
    .unwrap();
    assert_eq!(partial.cloud().max_sessions, 2);
    assert_eq!(partial.cloud().codex_sessions, 0);
    assert!(partial.cloud().enabled);
    let mut on = old.clone();
    on.cloud = Some(CloudPolicy {
        enabled: true,
        max_sessions: 0,
        codex_sessions: 0,
    });
    let json = serde_json::to_string(&on).unwrap();
    assert_eq!(serde_json::from_str::<FleetSettings>(&json).unwrap(), on);
    assert!(on.validate().is_ok());
    assert_eq!(summary(&old, &on), "cloud: on, at most 0 sessions");
    on.cloud = Some(CloudPolicy {
        enabled: false,
        max_sessions: 1,
        codex_sessions: 2,
    });
    let json = serde_json::to_string(&on).unwrap();
    assert_eq!(serde_json::from_str::<FleetSettings>(&json).unwrap(), on);
    assert!(on.validate().is_ok());
    assert_eq!(
        summary(&old, &on),
        "cloud: off, at most 1 sessions, Codex keeps 2 open whether the cloud is on or off"
    );
    on.cloud = Some(CloudPolicy {
        enabled: true,
        max_sessions: MAX_CLOUD_SESSIONS + 1,
        codex_sessions: 0,
    });
    assert!(on.validate().is_err());
    on.cloud = Some(CloudPolicy {
        enabled: false,
        max_sessions: 1,
        codex_sessions: MAX_CLOUD_SESSIONS + 1,
    });
    assert!(on.validate().is_err());
}

#[test]
fn change_summary_names_edits_and_removed_entries() {
    let before = FleetSettings {
        machines: BTreeMap::from([("host".to_owned(), MachineSetting::default())]),
        providers: BTreeMap::from([("agent".to_owned(), ProviderSetting::default())]),
        ..FleetSettings::default()
    };
    let mut after = before.clone();
    after.version += 1;
    after.machines.clear();
    after.providers.get_mut("agent").unwrap().share = 50;
    assert_eq!(
        summary(&before, &after),
        "machine host: defaults restored | provider agent: on, share 50, stop at 99%"
    );
    after
        .providers
        .get_mut("agent")
        .unwrap()
        .five_hour_stop_percent = Some(85);
    assert!(
        summary(&before, &after)
            .ends_with("provider agent: on, share 50, stop at 85% of 5-hour, 99% of weekly")
    );
}

/// The freeze setting reads as a setting, never as a freeze in force: the old line,
/// `landings freeze: on`, was read as one while no emergency existed.
#[test]
fn the_freeze_setting_is_not_shown_as_a_freeze_in_force() {
    let enabled = FleetSettings::default();
    assert!(
        enabled
            .freeze_line()
            .contains("enabled (`ignite emergency` shows")
    );
    let disabled = FleetSettings {
        freeze_landings: Some(false),
        ..FleetSettings::default()
    };
    assert_eq!(
        disabled.freeze_line(),
        "automatic landings freeze: disabled"
    );
    assert_eq!(
        summary(&enabled, &disabled),
        "automatic landings freeze: disabled"
    );
}
