use ignite_core::tipround::shared::train::JoinStep;

use super::*;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{
    FamilyVerdictAge, Lease, MissingEvidence, Mutation, Phase, Pin, Record, Report, TrainId,
    VerdictAges,
};

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn key(name: &str) -> ResultKey {
    ResultKey {
        check: name.parse().unwrap(),
        hash: "ab".repeat(32).parse().unwrap(),
        platform: Some(Os::Linux),
    }
}

/// The train block `ignite fleet` would print for a verifying train at `pin`.
fn report(pin: &Pin) -> Report {
    let record = Record {
        pin: pin.clone(),
        expected_master: "a".repeat(40).parse().unwrap(),
        cutoff: at("2026-12-15T22:00:00.000Z"),
        cut: "b".repeat(40).parse().unwrap(),
        started_at: at("2026-12-15T22:01:00.000Z"),
        phase: Phase::Verifying,
        blocked: None,
        broken_build: None,
        first_failure_at: None,
        defer_at: None,
        escalate_at: at("2026-12-16T04:01:00.000Z"),
        exclusion_conflict: None,
        owed: Vec::new(),
        retired: false,
        verification_blocks: std::collections::BTreeMap::new(),
    };
    let deadline = record.started_at.plus_seconds(180.0 * 60.0);
    Report {
        latest: Some(record),
        deadline: Some(deadline),
        wait_hours: Some(2.5),
        pending_boundary: None,
        next_boundary: None,
        rollback: None,
        missing_evidence: vec![MissingEvidence {
            platform: Os::Linux,
            host: Some("cygnus".into()),
            listing_incomplete: true,
            without_verdict: 1,
            failed: 0,
            missing_examples: vec![key("unit:waiting")],
        }],
        dispositions: vec![],
        hub_lag: None,
        progress: vec![],
        verdict_ages: Some(VerdictAges {
            measured_at: at("2026-12-16T00:00:00.000Z"),
            families: vec![FamilyVerdictAge {
                family: "unit".into(),
                check: "unit:stale".parse().unwrap(),
                newest: at("2026-12-14T21:00:00.000Z"),
                checks: 12,
            }],
        }),
    }
}

/// `ignite train show` prints `ignite fleet`'s train block, the rest of the record, each
/// platform's evidence counts and the journal in time order, with times in Pacific time.
#[test]
fn show_prints_the_record_the_evidence_counts_and_the_journal() {
    let pin = Pin {
        train: TrainId(1),
        generation: 2,
        head: "c".repeat(40).parse().unwrap(),
    };
    let mut shown: Response = serde_json::from_str(r#"{"version":1,"status":{}}"#).unwrap();
    shown.report = Some(Box::new(report(&pin)));
    let evidence = |platform, listing_complete, passed| EvidenceCount {
        pin: pin.clone(),
        platform,
        listing_complete,
        required: 2,
        passed,
        failed: vec![],
    };
    shown.evidence_counts = vec![evidence(Os::Linux, false, 1), evidence(Os::Macos, true, 2)];
    let first = Pin {
        generation: 1,
        ..pin.clone()
    };
    shown.journal = vec![Effect {
        repair: None,
        removed_groups: vec![],
        races: vec![],
        displaced_catches: vec![],
        intent: Mutation {
            lease: Lease {
                pin: first.clone(),
                writer: "m-a".parse().unwrap(),
                serial: 1,
                expires_at: at("2026-12-15T22:11:00.000Z"),
            },
            operation: Operation::Cut,
            expected_ref: None,
            target: "b".repeat(40).parse().unwrap(),
        },
        intended_at: at("2026-12-15T22:01:00.000Z"),
        observed: None,
        finalized_at: Some(at("2026-12-15T22:02:00.000Z")),
    }];
    shown.remedies = vec![
        RemedyEntry {
            remedy: Remedy::Recut,
            pin: first,
            machine: "m-b".parse().unwrap(),
            reason: "evidence from a broken release".into(),
            at: at("2026-12-15T23:30:00.000Z"),
        },
        RemedyEntry {
            remedy: Remedy::Relist(Os::Linux),
            pin,
            machine: "m-b".parse().unwrap(),
            reason: "listing changed".into(),
            at: at("2026-12-16T00:15:00.000Z"),
        },
    ];
    shown.join_steps = vec![
        JoinStepEntry {
            step: JoinStep::Gate,
            at: at("2026-12-16T00:20:00.000Z"),
            ended_at: Some(at("2026-12-16T00:21:30.000Z")),
        },
        JoinStepEntry {
            step: JoinStep::Lease,
            at: at("2026-12-16T00:21:30.000Z"),
            ended_at: None,
        },
    ];
    let cut = "b".repeat(40);
    let head = "c".repeat(40);
    let master = "a".repeat(40);
    let expected = format!(
        "Release train 1 is verifying. Cut {cut} at Tue Dec 15 2:00 PM Pacific. Head {head} \
         (generation 2). Active for 2.50 h.
  Deadline Tue Dec 15 5:01 PM Pacific: 150 of 180 min since the cut.
  Evidence for cygnus (listing incomplete, 1 without a verdict, 0 failed). Waiting for unit:waiting.
  Oldest master verdict in unit: unit:stale at Mon Dec 14 1:00 PM Pacific (27.0 h old, over the 24-hour bound; measured Tue Dec 15 4:00 PM Pacific).
  Expected master {master}. Started Tue Dec 15 2:01 PM Pacific. Escalates Tue Dec 15 8:01 PM Pacific.
  linux evidence (generation 2): listing incomplete, 2 required, 1 passed, 0 failed, 1 without a verdict.
  macos evidence (generation 2): listing complete, 2 required, 2 passed, 0 failed, 0 without a verdict.
Journal:
  Tue Dec 15 2:01 PM Pacific Cut (generation 1) by m-a: nothing to {cut}. Finished Tue Dec 15 2:02 PM Pacific.
  Tue Dec 15 3:30 PM Pacific Recut (generation 1) by m-b: evidence from a broken release
  Tue Dec 15 4:15 PM Pacific Relist linux (generation 2) by m-b: listing changed
  Tue Dec 15 4:20 PM Pacific Join with staging: running the staging gate. Took 1.5 min.
  Tue Dec 15 4:21 PM Pacific Join with staging: waiting for the staging lease. Not finished.
"
    );
    assert_eq!(render(&shown), expected);
}

#[test]
fn show_says_when_trains_are_not_configured() {
    let shown: Response = serde_json::from_str(r#"{"version":1,"status":{}}"#).unwrap();
    assert_eq!(render(&shown), "Release trains are not configured.\n");
}

#[test]
fn a_remedy_names_a_known_platform_and_a_reason() {
    use crate::args::{Cli, Command};
    use clap::Parser;
    let parse = |args: &[&str]| Cli::try_parse_from(args).map(|cli| cli.command);
    let Ok(Command::Train {
        command: TrainCommand::Relist { platform, reason },
    }) = parse(&["ignite", "train", "relist", "linux", "--reason", "stuck"])
    else {
        panic!("relist did not parse");
    };
    assert_eq!(
        (os(&platform).unwrap(), reason.as_str()),
        (Os::Linux, "stuck")
    );
    assert!(os("beos").is_err());
    assert!(parse(&["ignite", "train", "recut"]).is_err());
}
