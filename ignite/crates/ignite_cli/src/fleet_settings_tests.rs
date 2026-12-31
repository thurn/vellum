use super::*;
use clap::Parser;
use ignite_core::fleet::CloudPolicy;

use crate::args::{Cli, Command};

fn operator() -> Editor {
    Editor {
        now: Timestamp::EPOCH,
        session: false,
    }
}

fn machine(state: State, for_hours: Option<f64>, indefinitely: bool) -> FleetCommand {
    FleetCommand::Machine {
        name: "cygnus".to_owned(),
        state: Some(state),
        part_time: None,
        for_hours,
        indefinitely,
        trees_root: None,
        tree_space_gb: None,
        tree_ceiling_gb: None,
        speed: None,
    }
}

/// A session's checks-only or off state ends after four hours unless it says otherwise;
/// the operator's lasts until changed.
#[test]
fn a_session_state_gets_an_end_unless_kept_indefinitely() {
    let now = Timestamp::parse("2026-11-26T12:42:00Z").unwrap();
    let until = |command: &FleetCommand, session: bool| {
        let mut settings = FleetSettings::default();
        command.apply(&mut settings, Editor { now, session });
        settings.machine("cygnus").state_until
    };
    let four = Some(now.plus_seconds(4.0 * 3600.0));
    assert_eq!(until(&machine(State::ChecksOnly, None, false), true), four);
    assert_eq!(until(&machine(State::Off, None, true), true), None);
    assert_eq!(until(&machine(State::ChecksOnly, None, false), false), None);
    assert_eq!(
        until(&machine(State::Off, Some(1.0), false), false),
        Some(now.plus_seconds(3600.0))
    );
    assert_eq!(until(&machine(State::Active, Some(1.0), false), true), None);
}

#[test]
fn part_time_can_be_set_and_cleared_and_survives_a_state_edit() {
    let mut settings = FleetSettings::default();
    let parse = |value| {
        let cli =
            Cli::try_parse_from(["ignite", "fleet", "machine", "cygnus", "--part-time", value])
                .unwrap();
        let Command::Fleet {
            command: Some(command),
        } = cli.command
        else {
            panic!("expected a fleet machine command");
        };
        command
    };
    parse("on").apply(&mut settings, operator());
    assert!(settings.machine("cygnus").part_time);
    assert!(summary(&FleetSettings::default(), &settings).contains("part-time on"));

    machine(State::Off, None, false).apply(&mut settings, operator());
    assert_eq!(settings.machine("cygnus").state, MachineState::Off);
    assert!(settings.machine("cygnus").part_time);
    let enabled = settings.clone();

    parse("off").apply(&mut settings, operator());
    assert!(!settings.machine("cygnus").part_time);
    assert!(summary(&enabled, &settings).contains("part-time off"));
    assert!(json!(settings.machine("cygnus")).get("part_time").is_none());
}

/// `ignite fleet cloud --max-sessions 0` changes only the cap, keeps the cloud on, and the
/// change's summary (which the hub records in the settings history) names the new policy.
#[test]
fn fleet_cloud_edits_the_cloud_policy() {
    let before = FleetSettings {
        cloud: Some(CloudPolicy {
            enabled: true,
            max_sessions: 3,
            codex_sessions: 1,
        }),
        ..FleetSettings::default()
    };
    let command = FleetCommand::Cloud {
        command: None,
        on: false,
        off: false,
        max_sessions: Some(0),
        codex_sessions: None,
    };
    let mut sent = Vec::new();
    let result = edit(&command, before.clone(), operator(), |update| {
        sent.push(update.settings.clone());
        Ok(update.settings.clone())
    })
    .unwrap();
    let after = CloudPolicy {
        enabled: true,
        max_sessions: 0,
        codex_sessions: 1,
    };
    assert_eq!(sent[0].cloud, Some(after));
    assert_eq!(
        result.text,
        "cloud: on, at most 0 sessions, Codex keeps 1 open whether the cloud is on or off"
    );
    let mut off = before.clone();
    FleetCommand::Cloud {
        command: None,
        on: false,
        off: true,
        max_sessions: None,
        codex_sessions: None,
    }
    .apply(&mut off, operator());
    assert_eq!(off.cloud().max_sessions, 3);
    assert_eq!(off.cloud().codex_sessions, 1);
    assert!(!off.cloud().enabled);
    let mut codex = before;
    FleetCommand::Cloud {
        command: None,
        on: false,
        off: false,
        max_sessions: None,
        codex_sessions: Some(2),
    }
    .apply(&mut codex, operator());
    assert!(codex.cloud().enabled);
    assert_eq!(codex.cloud().max_sessions, 3);
    assert_eq!(codex.cloud().codex_sessions, 2);
}

#[test]
fn a_conflict_reapplies_only_the_requested_fields_to_the_current_version() {
    let command = FleetCommand::Provider {
        name: "agent".to_owned(),
        on: false,
        off: false,
        share: Some(50),
        stop_percent: None,
        five_hour_stop_percent: None,
        ignore_usage_threshold: None,
        pace: None,
        fallback: None,
        monthly_dollars: None,
        cloud_sessions: None,
        reserve_for: None,
    };
    let mut current = FleetSettings {
        version: 2,
        ..FleetSettings::default()
    };
    current
        .providers
        .entry("agent".to_owned())
        .or_default()
        .enabled = false;

    let mut calls = Vec::new();
    let result = edit(&command, FleetSettings::default(), operator(), |update| {
        calls.push(update.clone());
        if calls.len() == 1 {
            return Err(Failure {
                exit: Exit::Conflict,
                message: "first conflict".to_owned(),
                body: Some(json!(current)),
            });
        }
        Ok(update.settings.clone())
    })
    .unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].version, 0);
    assert!(calls[0].settings.provider("agent").enabled);
    assert_eq!(calls[1].version, 2);
    assert!(!calls[1].settings.provider("agent").enabled);
    assert_eq!(calls[1].settings.provider("agent").share, 50);
    assert!(result.text.contains("off, share 50"));
}

#[test]
fn pool_general_keeps_sources_and_reapplies_after_a_conflict() {
    let command = FleetCommand::Pool {
        general: Some(400),
        source: Vec::new(),
    };
    let mut sources = std::collections::BTreeMap::new();
    sources.insert(ignite_core::shares::Source::ALL[0], 7);
    let mut current = FleetSettings {
        version: 2,
        ..FleetSettings::default()
    };
    current.allocations = Some(ignite_core::fleet::Allocations {
        general: Some(5),
        sources: sources.clone(),
    });

    let mut calls = Vec::new();
    let result = edit(&command, FleetSettings::default(), operator(), |update| {
        calls.push(update.clone());
        if calls.len() == 1 {
            return Err(Failure {
                exit: Exit::Conflict,
                message: "conflict".to_owned(),
                body: Some(json!(current)),
            });
        }
        Ok(update.settings.clone())
    })
    .unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[0].settings.allocations.as_ref().unwrap().general,
        Some(400)
    );
    assert_eq!(calls[1].version, 2);
    let sent = calls[1].settings.allocations.as_ref().unwrap();
    assert_eq!(sent.general, Some(400));
    assert_eq!(sent.sources, sources);
    assert!(result.text.contains("general pool weight 5 -> 400"));
}

#[test]
fn fleet_prints_the_last_train_round_and_a_finish_beyond_the_boundary() {
    let now = Timestamp::parse("2026-12-15T01:30:00Z").unwrap();
    let view: FleetView = serde_json::from_value(json!({
        "settings": FleetSettings::default(), "changes": [], "machines": [], "usage": [], "holds": {},
        "train": {
            "latest": {
                "pin": {"train": 1, "generation": 1, "head": "abcd123"},
                "expected_master": "abcd000", "cutoff": now, "cut": "abcd123",
                "started_at": now, "phase": "verifying", "escalate_at": now.plus_seconds(21600.)
            },
            "missing_evidence": [], "dispositions": [],
            "next_boundary": now.plus_seconds(1800.),
            "progress": [{
                "platform": "linux", "verdicts_at": now.plus_seconds(-900.),
                "verdicts_per_hour": 12, "estimated_finish": now.plus_seconds(3600.),
                "last_round": {
                    "pin": {"train": 1, "generation": 1, "head": "abcd123"},
                    "platform": "linux", "started_at": now.plus_seconds(-60.), "ended_at": now,
                    "ran": 0, "cached": 0, "verdicts": 23, "error": "listing failed"
                }
            }]
        }
    })).unwrap();
    let text = render(&view);
    assert!(
        text.contains("linux. Last round ended Mon Dec 14 5:30 PM Pacific (listing failed)"),
        "{text}"
    );
    assert!(
        text.contains("Last progress Mon Dec 14 5:15 PM Pacific"),
        "{text}"
    );
    assert!(
        text.contains("12 verdicts/hour over the last hour"),
        "{text}"
    );
    assert!(
        text.contains("Estimated finish Mon Dec 14 6:30 PM Pacific (after the next boundary)"),
        "{text}"
    );
}
