use super::*;
use crate::ids::MachineId;

const HOST: &str = "x86_64-unknown-linux-gnu";

fn at(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}

/// 9 AM Pacific, between the cuts at 8 AM and noon.
fn now() -> Timestamp {
    at("2026-12-28T17:00:00Z")
}

fn pin(channel: &str) -> Pin {
    Pin::parse(&format!(
        "[toolchain]\nchannel = \"{channel}\"\ncomponents = [\"clippy\"]\n\
         targets = [\"aarch64-unknown-linux-musl\"]\nprofile = \"minimal\"\n"
    ))
    .unwrap()
}

fn installed(version: &str) -> Installed {
    Installed {
        version: version.to_owned(),
        components: [
            format!("rustc-{HOST}"),
            format!("clippy-preview-{HOST}"),
            format!("rust-std-{HOST}"),
            "rust-std-aarch64-unknown-linux-musl".to_owned(),
        ]
        .into(),
    }
}

fn machine(name: &str, versions: &[&str]) -> MachineVersion {
    MachineVersion {
        machine: MachineId::new(name).unwrap(),
        name: name.to_owned(),
        version: "aaaaaaa".to_owned(),
        last_seen: now(),
        state: MachineState::Active,
        state_until: None,
        toolchains: Some(versions.iter().map(|v| installed(v)).collect()),
    }
}

fn plan() -> Rollout {
    Rollout {
        owner: "ada".to_owned(),
        from: "1.98.1".to_owned(),
        to: "1.101.0".to_owned(),
        first_cut: at("2026-12-28T20:00:00Z"),
        expected_checks: 600_000,
        budget_minutes: 420,
        cloud_image: Some("the snapshot of December 27".to_owned()),
    }
}

/// The problems of moving from `from` to `to` after `edit` changed an otherwise safe proposal.
fn problems(from: &str, to: &str, edit: impl FnOnce(&mut Proposal<'_>)) -> Vec<String> {
    let (from, to, plan) = (pin(from), pin(to), plan());
    let machines = [machine("one", &["1.98.1", "1.101.0"])];
    let in_use = [("the release train".to_owned(), pin("1.98.1"))];
    let mut proposal = Proposal {
        from: &from,
        to: &to,
        in_use: &in_use,
        plan: Some(&plan),
        machines: &machines,
        interval_hours: Some(4),
        cloud: true,
        on_train: false,
        now: now(),
    };
    edit(&mut proposal);
    proposal.problems()
}

fn upgrade(edit: impl FnOnce(&mut Proposal<'_>)) -> Vec<String> {
    problems("1.98.1", "1.101.0", edit)
}

#[track_caller]
fn refused_for(problems: &[String], words: &str) {
    assert!(
        matches!(problems, [one] if one.contains(words)),
        "wanted one problem with {words:?}: {problems:?}"
    );
}

#[test]
fn a_planned_upgrade_and_its_rollback_are_safe_with_both_compilers_everywhere() {
    assert_eq!(upgrade(|_| ()), [""; 0]);
    assert_eq!(problems("1.101.0", "1.98.1", |_| ()), [""; 0]);
}

#[test]
fn an_upgrade_without_a_matching_plan_is_refused() {
    refused_for(&upgrade(|p| p.plan = None), "plans no change from 1.98.1");
    let other = problems("1.98.1", "1.102.0", |_| ());
    assert!(other[0].contains("plans no change from 1.98.1 to 1.102.0"));
}

#[test]
fn every_part_of_the_plan_is_required() {
    for (edit, words) in [
        (
            (|p: &mut Rollout| p.owner = " ".to_owned()) as fn(&mut Rollout),
            "no owner",
        ),
        (|p| p.expected_checks = 0, "no budget"),
        (|p| p.budget_minutes = 0, "no budget"),
        (|p| p.cloud_image = None, "no cloud image"),
    ] {
        let mut plan = plan();
        edit(&mut plan);
        let mut found = Vec::new();
        upgrade(|p| {
            found = Proposal {
                plan: Some(&plan),
                ..*p
            }
            .problems();
        });
        refused_for(&found, words);
    }
    let mut local = plan();
    local.cloud_image = None;
    let mut found = Vec::new();
    upgrade(|p| {
        found = Proposal {
            plan: Some(&local),
            cloud: false,
            ..*p
        }
        .problems();
    });
    assert_eq!(found, [""; 0]);
}

#[test]
fn the_pin_lands_only_in_the_interval_before_its_planned_cut() {
    for outside in ["2026-12-28T15:59:00Z", "2026-12-28T20:00:00Z"] {
        let problems = upgrade(|p| {
            p.now = at(outside);
            p.interval_hours = Some(4);
        });
        assert!(
            problems.iter().any(|p| p.contains("enters the cut at")),
            "{outside}: {problems:?}"
        );
    }
    // A rollback does not wait for a cut.
    let late = problems("1.101.0", "1.98.1", |p| p.now = at("2026-12-29T03:00:00Z"));
    assert_eq!(late, [""; 0]);
}

#[test]
fn a_channel_that_moves_by_itself_is_refused() {
    for channel in ["stable", "1.101", "nightly-2026-12-01", "1..0"] {
        assert!(!is_release(channel), "{channel}");
    }
    let problems = problems("1.98.1", "stable", |_| ());
    assert!(
        problems[0].contains("not one exact release"),
        "{problems:?}"
    );
}

#[test]
fn a_machine_without_both_compilers_blocks_the_rollout_unless_it_is_kept_off() {
    let mut both = machine("one", &["1.98.1", "1.101.0"]);
    let mut new_only = machine("two", &["1.101.0"]);
    let of = |machines: &[MachineVersion]| {
        let mut found = Vec::new();
        upgrade(|p| found = Proposal { machines, ..*p }.problems());
        found
    };
    refused_for(&of(&[both.clone(), new_only.clone()]), "two lacks 1.98.1");
    refused_for(&of(&[machine("two", &["1.98.1"])]), "two lacks 1.101.0");
    refused_for(&of(&[]), "lists no machine");

    new_only.state = MachineState::Off;
    assert_eq!(of(&[both.clone(), new_only.clone()]), [""; 0]);
    new_only.state_until = Some(at("2026-12-28T21:00:00Z"));
    refused_for(&of(&[both.clone(), new_only]), "turns back on by itself");

    both.toolchains = None;
    refused_for(&of(&[both]), "has not reported its compilers");
}

#[test]
fn a_silent_machine_blocks_an_upgrade_and_not_a_rollback() {
    let mut silent = machine("one", &["1.98.1", "1.101.0"]);
    silent.last_seen = at("2026-12-28T16:40:00Z");
    let machines = [silent];
    let of = |from: &str, to: &str| {
        let mut found = Vec::new();
        problems(from, to, |p| {
            found = Proposal {
                machines: &machines,
                ..*p
            }
            .problems();
        });
        found
    };
    refused_for(&of("1.98.1", "1.101.0"), "last reported at");
    assert_eq!(of("1.101.0", "1.98.1"), [""; 0]);
}

#[test]
fn missing_components_and_targets_are_named() {
    let mut partial = machine("one", &["1.98.1", "1.101.0"]);
    let newest = &mut partial.toolchains.as_mut().unwrap()[1];
    newest.components = [format!("rustc-{HOST}"), format!("rust-std-{HOST}")].into();
    let machines = [partial];
    let mut found = Vec::new();
    upgrade(|p| {
        found = Proposal {
            machines: &machines,
            ..*p
        }
        .problems();
    });
    refused_for(
        &found,
        "one lacks clippy, rust-std-aarch64-unknown-linux-musl of 1.101.0",
    );
}

/// On 2026-12-27 a machine that cross-compiled for Android with the old compiler had no Android
/// target for the new one, because the toolchain file does not list it.
#[test]
fn an_upgrade_needs_every_target_a_machine_has_for_the_old_compiler() {
    let mut cross = machine("one", &["1.98.1", "1.101.0"]);
    let add = |machine: &mut MachineVersion, release: usize, target: &str| {
        let installed = &mut machine.toolchains.as_mut().unwrap()[release];
        installed.components.insert(format!("rust-std-{target}"));
    };
    add(&mut cross, 0, "aarch64-linux-android");
    add(&mut cross, 0, "x86_64-pc-windows-msvc");
    let of = |from: &str, to: &str, cross: &MachineVersion| {
        // A machine that never had the targets does not need them.
        let machines = [cross.clone(), machine("two", &["1.98.1", "1.101.0"])];
        let mut found = Vec::new();
        problems(from, to, |p| {
            found = Proposal {
                machines: &machines,
                ..*p
            }
            .problems();
        });
        found
    };
    refused_for(
        &of("1.98.1", "1.101.0", &cross),
        "one lacks the targets aarch64-linux-android, x86_64-pc-windows-msvc of 1.101.0, which \
         its 1.98.1 has",
    );

    add(&mut cross, 1, "aarch64-linux-android");
    add(&mut cross, 1, "x86_64-pc-windows-msvc");
    add(&mut cross, 1, "aarch64-apple-ios-sim");
    assert_eq!(of("1.98.1", "1.101.0", &cross), [""; 0]);
    // A rollback does not wait for a target that was added after the upgrade.
    assert_eq!(of("1.101.0", "1.98.1", &cross), [""; 0]);
}

#[test]
fn a_compiler_that_a_train_still_uses_must_stay_installed() {
    let in_use = [("the release train".to_owned(), pin("1.97.0"))];
    let mut found = Vec::new();
    upgrade(|p| {
        found = Proposal {
            in_use: &in_use,
            ..*p
        }
        .problems();
    });
    refused_for(&found, "one lacks 1.97.0");
}

#[test]
fn a_train_repair_may_only_roll_back() {
    refused_for(
        &upgrade(|p| p.on_train = true),
        "cannot change its compiler",
    );
    let back = problems("1.101.0", "1.98.1", |p| p.on_train = true);
    assert_eq!(back, [""; 0]);
}
