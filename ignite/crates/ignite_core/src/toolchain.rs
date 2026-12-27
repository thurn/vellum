//! Planned upgrades of the compiler that a repository pins in its toolchain file.
//!
//! Every input hash names the compiler, so a new pin gives every check a new key. On
//! 2026-12-27 a new pin reached one machine without a plan while a release train was being
//! verified, and the train lost 622,446 results on an unchanged commit. This module decides
//! whether a change of the pin is safe to land: it reads nothing itself. `land/toolchain.rs`
//! in `ignite_daemon` collects the facts and refuses the landing (see "Upgrading the compiler"
//! in the design document).

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::fleet::MachineState;
use crate::ids::CheckName;
use crate::protocol::fleet::MachineVersion;
use crate::shutdown::pacific_text;
use crate::time::{Timestamp, next_pacific_boundary};

/// How long a machine that is not off may be silent before its inventory is out of date.
const SILENT_AFTER_SECONDS: f64 = 600.0;

/// What rustup puts before a target's name in its list of components: the standard library.
const TARGET_COMPONENT: &str = "rust-std-";

/// `[toolchain]` in `ignite.toml`; without it, a change of the compiler lands like any other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Toolchain {
    /// The toolchain file, relative to the checkout's root.
    pub file: String,
    /// The checks that must pass in the ticket's own tree, which has the new compiler, before a
    /// new pin may land.
    pub candidate: Vec<CheckName>,
    /// The upgrade in progress, or the last one, which also describes its rollback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollout: Option<Rollout>,
}

impl Toolchain {
    /// Checks the standing settings only. A mistake in the plan refuses the upgrade, and must
    /// not make `ignite.toml` unusable for every daemon.
    pub(crate) fn validate(&self) -> Result<(), (String, String)> {
        let empty = |key: &str| Err((format!("toolchain.{key}"), "must not be empty".to_owned()));
        if self.file.trim().is_empty() {
            return empty("file");
        }
        if self.candidate.is_empty() {
            return empty("candidate");
        }
        Ok(())
    }
}

/// `[toolchain.rollout]`: the plan of one upgrade.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rollout {
    /// Who watches the rollout and decides to roll it back.
    pub owner: String,
    /// The pin before the upgrade, which the fleet keeps installed.
    pub from: String,
    /// The pin after it.
    pub to: String,
    /// The release train cut that is to be the first with the new compiler. The new pin may
    /// land only in the interval that ends with this cut.
    pub first_cut: Timestamp,
    /// How many checks the upgrade is expected to run again. More than this is a reason to stop.
    pub expected_checks: u64,
    /// How many minutes of machine time the owner allows for those checks.
    pub budget_minutes: u32,
    /// The image of the cloud containers that was seen to hold both compilers. Required when
    /// the repository uses cloud workers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_image: Option<String>,
}

/// What a toolchain file asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub channel: String,
    pub components: BTreeSet<String>,
    pub targets: BTreeSet<String>,
}

impl Pin {
    /// Reads the text of a toolchain file.
    pub fn parse(text: &str) -> Result<Pin, String> {
        #[derive(Deserialize)]
        struct File {
            toolchain: Table,
        }
        #[derive(Deserialize)]
        struct Table {
            channel: String,
            #[serde(default)]
            components: BTreeSet<String>,
            #[serde(default)]
            targets: BTreeSet<String>,
        }
        let File { toolchain } =
            toml::from_str(text).map_err(|e| e.to_string().trim().to_owned())?;
        Ok(Pin {
            channel: toolchain.channel,
            components: toolchain.components,
            targets: toolchain.targets,
        })
    }

    /// What a machine with `installed` lacks to build with this pin; `None` when it lacks
    /// nothing.
    fn missing_from(&self, installed: &[Installed]) -> Option<String> {
        let Some(found) = installed.iter().find(|i| i.version == self.channel) else {
            return Some(self.channel.clone());
        };
        // Rustup records a component as its name, sometimes with `-preview`, and the platform
        // it is for. A target is the standard library component of that platform.
        let has = |name: &str| {
            found.components.iter().any(|have| {
                have == name
                    || have
                        .strip_prefix(name)
                        .is_some_and(|rest| rest.starts_with('-'))
            })
        };
        let lacks: Vec<String> = (self.components.iter().cloned())
            .chain(
                self.targets
                    .iter()
                    .map(|target| format!("{TARGET_COMPONENT}{target}")),
            )
            .filter(|name| !has(name))
            .collect();
        (!lacks.is_empty()).then(|| format!("{} of {}", lacks.join(", "), self.channel))
    }

    /// The targets a machine with `installed` has for `old` and not for this pin, though this
    /// pin's file does not list them; `None` when there are none. A setup verb adds such a
    /// target on the machines that cross-compile for it, to one release only, so installing
    /// this pin does not bring it along.
    fn targets_left_behind(&self, old: &Pin, installed: &[Installed]) -> Option<String> {
        let find = |pin: &Pin| installed.iter().find(|i| i.version == pin.channel);
        // `missing_from` names a release that is absent, and the listed targets.
        let (had, has) = (find(old)?, find(self)?);
        let left: Vec<&str> = (had.components.difference(&has.components))
            .filter_map(|component| component.strip_prefix(TARGET_COMPONENT))
            .filter(|target| !self.targets.contains(*target))
            .collect();
        (!left.is_empty()).then(|| {
            format!(
                "the targets {} of {}, which its {} has",
                left.join(", "),
                self.channel,
                old.channel
            )
        })
    }
}

/// One compiler release installed on a machine, as its daemon reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Installed {
    pub version: String,
    /// The components as rustup lists them, each with the platform it is for. An installed
    /// target is the component `rust-std-<target>`.
    pub components: BTreeSet<String>,
}

/// Whether `channel` names one release, such as `1.98.1`. A channel such as `stable` or `1.98`
/// moves by itself, on each machine at another time.
pub fn is_release(channel: &str) -> bool {
    let parts: Vec<&str> = channel.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// How a change of the toolchain file relates to the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The compiler stays; its components or targets change.
    Contents,
    /// From the plan's old pin to its new one.
    Upgrade,
    /// From the plan's new pin back to its old one.
    Rollback,
    /// The plan does not name this change, or there is no plan.
    Unplanned,
}

/// Everything the decision depends on.
#[derive(Debug)]
pub struct Proposal<'a> {
    pub from: &'a Pin,
    pub to: &'a Pin,
    /// The pins of other commits still being built, such as the release train's head, each with
    /// what it belongs to.
    pub in_use: &'a [(String, Pin)],
    pub plan: Option<&'a Rollout>,
    pub machines: &'a [MachineVersion],
    /// Hours between release train cuts; `None` when no trains run.
    pub interval_hours: Option<u32>,
    /// Whether cloud workers build this repository.
    pub cloud: bool,
    /// Whether the change would land on the release train itself.
    pub on_train: bool,
    pub now: Timestamp,
}

impl Proposal<'_> {
    pub fn step(&self) -> Step {
        let (from, to) = (&self.from.channel, &self.to.channel);
        match self.plan {
            _ if from == to => Step::Contents,
            Some(plan) if plan.from == *from && plan.to == *to => Step::Upgrade,
            Some(plan) if plan.from == *to && plan.to == *from => Step::Rollback,
            _ => Step::Unplanned,
        }
    }

    /// Every reason the change is not safe to land yet; none when it is.
    pub fn problems(&self) -> Vec<String> {
        let step = self.step();
        let mut problems = Vec::new();
        for pin in [self.from, self.to] {
            if !is_release(&pin.channel) {
                problems.push(format!(
                    "{} is not one exact release, so machines could build with different compilers",
                    pin.channel
                ));
            }
        }
        match (step, self.plan) {
            (Step::Upgrade, Some(plan)) => self.plan_problems(plan, &mut problems),
            (Step::Unplanned, _) => problems.push(format!(
                "[toolchain.rollout] in ignite.toml plans no change from {} to {}",
                self.from.channel, self.to.channel
            )),
            _ => {}
        }
        // A train is verified with the compiler it was cut with. A rollback is the exception,
        // because the train may have been cut with the compiler that has to go.
        if self.on_train && step != Step::Rollback {
            problems.push("a repair of the release train cannot change its compiler".to_owned());
        }
        self.fleet_problems(step, &mut problems);
        problems
    }

    fn plan_problems(&self, plan: &Rollout, problems: &mut Vec<String>) {
        if plan.owner.trim().is_empty() {
            problems.push("the rollout names no owner".to_owned());
        }
        if plan.expected_checks == 0 || plan.budget_minutes == 0 {
            problems.push(
                "the rollout has no budget: a new compiler runs every check that names it again"
                    .to_owned(),
            );
        }
        let image = plan.cloud_image.as_deref().unwrap_or_default();
        if self.cloud && image.trim().is_empty() {
            problems.push("the rollout names no cloud image that holds both compilers".to_owned());
        }
        if let Some(hours) = self.interval_hours {
            let next = next_pacific_boundary(self.now, hours);
            if plan.first_cut != next {
                problems.push(format!(
                    "a pin landed now enters the cut at {}, and the rollout plans it for the cut \
                     at {}",
                    pacific_text(next),
                    pacific_text(plan.first_cut)
                ));
            }
        }
    }

    /// The pins every machine needs until the last commit that uses them is finished.
    fn needed(&self) -> Vec<&Pin> {
        let mut needed: Vec<&Pin> = Vec::new();
        let in_use = self.in_use.iter().map(|(_, pin)| pin);
        for pin in [self.from, self.to].into_iter().chain(in_use) {
            if !needed.contains(&pin) {
                needed.push(pin);
            }
        }
        needed
    }

    fn fleet_problems(&self, step: Step, problems: &mut Vec<String>) {
        if self.machines.is_empty() {
            problems.push("the hub lists no machine, so no compiler is known".to_owned());
        }
        let needed = self.needed();
        for machine in self.machines {
            let name = &machine.name;
            let off = machine.state == MachineState::Off;
            let lacks: Option<String> = match &machine.toolchains {
                None => Some("has not reported its compilers".to_owned()),
                Some(installed) => {
                    // A rollback returns to a release that was in use, and must not wait for a
                    // target added since.
                    let left_behind = (step == Step::Upgrade)
                        .then(|| self.to.targets_left_behind(self.from, installed))
                        .flatten();
                    let lacks: Vec<String> = (needed.iter())
                        .filter_map(|pin| pin.missing_from(installed))
                        .chain(left_behind)
                        .collect();
                    (!lacks.is_empty()).then(|| format!("lacks {}", lacks.join(" and ")))
                }
            };
            match lacks {
                // A machine kept off is held out of the rollout.
                Some(_) if off && machine.state_until.is_none() => {}
                Some(lacks) if off => problems.push(format!(
                    "{name} {lacks} and turns back on by itself; turn it off with --indefinitely \
                     to hold it out"
                )),
                Some(lacks) => problems.push(format!("{name} {lacks}")),
                // A rollback must not wait for a machine that is down.
                None if !off
                    && step != Step::Rollback
                    && self.now.seconds_since(machine.last_seen) > SILENT_AFTER_SECONDS =>
                {
                    problems.push(format!(
                        "{name} is not off and last reported at {}",
                        pacific_text(machine.last_seen)
                    ));
                }
                None => {}
            }
        }
    }

    /// The facts a rollout owner reads: the pins still in use and each machine's part.
    pub fn facts(&self) -> Vec<(String, String)> {
        let mut facts = vec![(
            "pin".to_owned(),
            format!(
                "{} to {} ({})",
                self.from.channel,
                self.to.channel,
                self.step()
            ),
        )];
        if let Some(plan) = self.plan
            && matches!(self.step(), Step::Upgrade | Step::Rollback)
        {
            facts.push((
                "rollout".to_owned(),
                format!(
                    "owner {}, first cut {}, at most {} checks and {} minutes",
                    plan.owner,
                    pacific_text(plan.first_cut),
                    plan.expected_checks,
                    plan.budget_minutes
                ),
            ));
        }
        for (what, pin) in self.in_use {
            facts.push(("in use".to_owned(), format!("{what} uses {}", pin.channel)));
        }
        for machine in self.machines {
            let installed = machine.toolchains.as_ref().map_or_else(
                || "unknown compilers".to_owned(),
                |all| {
                    let versions: Vec<&str> = all.iter().map(|i| i.version.as_str()).collect();
                    format!("compilers {}", versions.join(", "))
                },
            );
            facts.push((
                "machine".to_owned(),
                format!("{} is {}, {installed}", machine.name, machine.state),
            ));
        }
        facts
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Step::Contents => "same compiler, other contents",
            Step::Upgrade => "the planned upgrade",
            Step::Rollback => "the planned upgrade's rollback",
            Step::Unplanned => "not planned",
        })
    }
}

#[cfg(test)]
#[path = "toolchain_tests.rs"]
mod tests;
