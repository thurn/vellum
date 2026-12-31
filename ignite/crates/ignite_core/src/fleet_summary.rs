//! The line that the fleet change log shows for a settings write.

use super::*;

/// Adds the changes to the General pool's weight and the sources' allocations to `changes`.
fn allocation_changes(before: &FleetSettings, after: &FleetSettings, changes: &mut Vec<String>) {
    let default = Allocations::default();
    let old = before.allocations.as_ref().unwrap_or(&default);
    let new = after.allocations.as_ref().unwrap_or(&default);
    let describe =
        |weight: Option<u32>| weight.map_or_else(|| "inherited".to_owned(), |n| n.to_string());
    if old.general != new.general {
        let weight =
            |general: Option<u32>| general.unwrap_or(crate::shares::DEFAULT_GENERAL_ALLOCATION);
        changes.push(format!(
            "general pool weight {} -> {}",
            weight(old.general),
            weight(new.general)
        ));
    }
    for source in Source::ALL {
        if old.sources.get(&source) != new.sources.get(&source) {
            changes.push(format!(
                "{} allocation {}",
                source.label(),
                describe(new.sources.get(&source).copied())
            ));
        }
    }
}

/// Adds the changes to the epic queues to `changes`.
fn queue_changes(before: &FleetSettings, after: &FleetSettings, changes: &mut Vec<String>) {
    let none = BTreeMap::new();
    let old = before.queues.as_ref().unwrap_or(&none);
    for (name, queue) in after.queues.iter().flatten() {
        if old.get(name) != Some(queue) {
            changes.push(format!("queue {name}: {}", queue.describe()));
        }
    }
}

/// One machine's entry in a fleet change log line.
fn machine_change(name: &str, previous: &MachineSetting, setting: &MachineSetting) -> String {
    let mut change = format!("machine {name}: {}", setting.state);
    if let Some(until) = setting.state_until {
        let _ = write!(change, " until {until}");
    }
    crate::shutdown::describe_change(previous.shutdown, setting.shutdown, &mut change);
    if previous.part_time != setting.part_time {
        let state = if setting.part_time { "on" } else { "off" };
        let _ = write!(change, ", part-time {state}");
    }
    let trees = &setting.trees;
    if previous.trees.trees_root != trees.trees_root {
        let _ = write!(
            change,
            ", trees root {}",
            trees.trees_root.as_deref().unwrap_or("repository default")
        );
    }
    if previous.trees.tree_space_gb != trees.tree_space_gb {
        let _ = write!(
            change,
            ", tree space {}",
            trees
                .tree_space_gb
                .map_or_else(|| "unset".to_owned(), |space| space.to_string())
        );
    }
    if previous.trees.tree_ceiling_gb != trees.tree_ceiling_gb {
        let _ = write!(change, ", tree ceiling {} GB", trees.tree_ceiling_gb);
    }
    if previous.speed != setting.speed {
        match setting.speed {
            Some(speed) => {
                let _ = write!(change, ", speed {speed}");
            }
            None => change.push_str(", speed measured"),
        }
    }
    change
}

/// One line describing the entries changed in a fleet settings write.
pub fn summary(before: &FleetSettings, after: &FleetSettings) -> String {
    let mut changes = Vec::new();
    for name in before
        .machines
        .keys()
        .chain(after.machines.keys())
        .collect::<BTreeSet<_>>()
    {
        match after.machines.get(name) {
            Some(setting) if before.machines.get(name) != Some(setting) => {
                changes.push(machine_change(name, &before.machine(name), setting));
            }
            None => changes.push(format!("machine {name}: defaults restored")),
            Some(_) => {}
        }
    }
    for name in before
        .providers
        .keys()
        .chain(after.providers.keys())
        .collect::<BTreeSet<_>>()
    {
        match after.providers.get(name) {
            Some(setting) if before.providers.get(name) != Some(setting) => {
                let cloud = setting.cloud_sessions.map_or_else(String::new, |most| {
                    format!(", at most {most} cloud sessions")
                });
                changes.push(format!(
                    "provider {name}: {}, share {}, {}{cloud}",
                    setting.state(),
                    setting.share,
                    setting.usage_policy()
                ));
            }
            None => changes.push(format!("provider {name}: defaults restored")),
            Some(_) => {}
        }
    }
    reservation_changes(before, after, &mut changes);
    allocation_changes(before, after, &mut changes);
    queue_changes(before, after, &mut changes);
    if before.cloud() != after.cloud() {
        let cloud = after.cloud();
        let state = if cloud.enabled { "on" } else { "off" };
        // `enabled` governs Claude sessions only, so the summary says that Codex sessions go on
        // starting when the cloud is switched off: on 2026-12-08 "cloud: off" left four Codex
        // sessions starting through a fleet-wide pause.
        let codex = if cloud.codex_sessions > 0 || before.cloud().codex_sessions > 0 {
            format!(
                ", Codex keeps {} open whether the cloud is on or off",
                cloud.codex_sessions
            )
        } else {
            String::new()
        };
        changes.push(format!(
            "cloud: {state}, at most {} sessions{codex}",
            cloud.max_sessions
        ));
    }
    if before.freeze_landings() != after.freeze_landings() {
        let state = if after.freeze_landings() {
            "enabled"
        } else {
            "disabled"
        };
        changes.push(format!("automatic landings freeze: {state}"));
    }
    if changes.is_empty() {
        "No fleet settings changed".to_owned()
    } else {
        changes.join(" | ")
    }
}

/// Adds the changes to the providers' reservations to `changes`.
fn reservation_changes(before: &FleetSettings, after: &FleetSettings, changes: &mut Vec<String>) {
    let none = BTreeMap::new();
    let old = before.reservations.as_ref().unwrap_or(&none);
    let new = after.reservations.as_ref().unwrap_or(&none);
    for name in old.keys().chain(new.keys()).collect::<BTreeSet<_>>() {
        match new.get(name) {
            Some(label) if old.get(name) != Some(label) => {
                changes.push(format!("provider {name}: reserved for {label}"));
            }
            None => changes.push(format!("provider {name}: no longer reserved")),
            Some(_) => {}
        }
    }
}
