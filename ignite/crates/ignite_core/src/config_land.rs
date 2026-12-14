//! The landing, candidate and revert settings in `ignite.toml` control when a change may
//! land, when verification starts and when a round reverts a landing. Omitting these
//! settings keeps strict landings, continuous verification and no automatic reverts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Config, Os};
use crate::fleet::FleetSettings;
use crate::ids::CheckName;

/// How `ignite land` lands a change that touches none of Ignite's own source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LandMode {
    /// Rebase the ticket tree onto the tip and run the gate there, again after every lost race.
    #[default]
    Strict,
    /// Land by a verdict: a gate that passed for the same files on the same base. The commits
    /// are rebased onto the tip in git's object database. An overlapping replay runs the
    /// checks in `recheck_on_overlap` before pushing.
    Verdict,
}

/// `[land]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Land {
    #[serde(default)]
    pub mode: LandMode,
    /// In verdict mode, a base committed longer ago than this is rebased onto the tip and
    /// checked again before the change lands.
    #[serde(default = "default_max_base_age_hours")]
    pub max_base_age_hours: f64,
    /// Checks to run on the replayed commit when the ticket and the commits since its
    /// gated base change a common path.
    #[serde(default)]
    pub recheck_on_overlap: Vec<CheckName>,
    /// In verdict mode, when commits have landed since the gated base, run the families
    /// declared `builds = true` that the gate judged again on the replayed commit before
    /// pushing, so that two changes which each compile alone but not together are refused
    /// instead of breaking the tip.
    #[serde(default)]
    pub recheck_builds: bool,
}

impl Default for Land {
    fn default() -> Self {
        Self {
            mode: LandMode::default(),
            max_base_age_hours: default_max_base_age_hours(),
            recheck_on_overlap: Vec::new(),
            recheck_builds: false,
        }
    }
}

fn default_max_base_age_hours() -> f64 {
    12.0
}

/// `[candidate]`. An omitted section keeps continuous tip verification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Candidate {
    pub enabled: bool,
    /// How many distinct landings trigger a round before the wait expires.
    pub landings: usize,
    /// Minutes after the hub accepted the oldest outstanding landing.
    pub max_wait_minutes: u64,
    /// The total CPU allowance across the machines verifying one candidate.
    pub budget_cpu_minutes: u64,
    pub revert_first: bool,
    /// Override the machine that verifies a particular platform.
    pub canonical_hosts: BTreeMap<Os, String>,
    /// Give each canonical host its own share of `budget_cpu_minutes`, in proportion to the
    /// measured cost of the checks it last asked to run, instead of one number that the first
    /// host to reserve can spend alone. Off keeps the single shared allowance.
    pub platform_shares: bool,
}

impl Default for Candidate {
    fn default() -> Self {
        Self {
            enabled: false,
            landings: 12,
            max_wait_minutes: 90,
            budget_cpu_minutes: 180,
            revert_first: false,
            canonical_hosts: BTreeMap::new(),
            platform_shares: false,
        }
    }
}

impl Config {
    /// Use this for verifier assignment, revert policy and incident handling. Disabling
    /// candidates restores the previous behavior even when the other keys remain set.
    pub fn effective_candidate(&self) -> Option<&Candidate> {
        self.candidate.enabled.then_some(&self.candidate)
    }

    /// The operator can disable automatic freezes in either mode. A manual emergency
    /// is independent of this setting.
    pub fn auto_freeze(&self, fleet: &FleetSettings) -> bool {
        fleet.freeze_landings() && (self.effective_candidate().is_none() || self.rules.auto_freeze)
    }

    pub(super) fn validate_candidate(&self) -> Result<(), (String, String)> {
        let Some(candidate) = self.effective_candidate() else {
            return Ok(());
        };
        for (key, zero) in [
            ("landings", candidate.landings == 0),
            ("max_wait_minutes", candidate.max_wait_minutes == 0),
            ("budget_cpu_minutes", candidate.budget_cpu_minutes == 0),
        ] {
            if zero {
                return Err((format!("candidate.{key}"), "must be above zero".to_owned()));
            }
        }
        for (os, host) in &candidate.canonical_hosts {
            if host.trim().is_empty()
                || (!self.machine.is_empty()
                    && self
                        .machine(host)
                        .is_none_or(|machine| machine.os.is_some_and(|declared| declared != *os)))
            {
                return Err((
                    format!("candidate.canonical_hosts.{os}"),
                    format!("must name a machine that runs {os}"),
                ));
            }
        }
        Ok(())
    }
}

/// `[revert]`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revert {
    /// A tip round reverts the landing that made a build check fail (a check of a family
    /// declared `builds = true`), instead of only reporting a regression.
    #[serde(default)]
    pub broken_build: bool,
    /// How long the oldest unverified landing may wait before a required non-build check can
    /// trigger a revert. Unset leaves those failures to regression tickets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stall_minutes: Option<u64>,
    /// A tip round can revert a replayed landing without waiting for a stall when a protected
    /// check or one with a recorded product catch passes just before the landing and fails with
    /// it. This applies when the gate ran on an older base and an intervening landing changed
    /// what the check reads. The reopened ticket lands again through a gate on the tip.
    #[serde(default)]
    pub replayed: bool,
    /// Checks that validate inputs needed to list required families. An automatic
    /// revert must pass these checks when it changes what they read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preflight_checks: Vec<CheckName>,
}

#[cfg(test)]
mod tests {
    use crate::config::Config;

    const MINIMAL: &str = r#"
[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = ".worktrees"
checks = "checks"

[hub]
url = "https://hub.example.ts.net:8443"
project = "demo"

[gate]
threshold = 0.004
"#;

    #[test]
    fn an_enabled_candidate_needs_positive_limits_and_valid_canonical_hosts() {
        for (key, value) in [
            ("landings", "0"),
            ("max_wait_minutes", "0"),
            ("budget_cpu_minutes", "0"),
            ("canonical_hosts.linux", r#""""#),
            ("canonical_hosts.linux", r#""other""#),
            ("canonical_hosts.macos", r#""runner""#),
        ] {
            let text = format!(
                "{MINIMAL}\n[machine.runner]\nos = \"linux\"\n[candidate]\nenabled = true\n{key} = {value}\n"
            );
            let error = Config::parse("settings", &text).unwrap_err();
            assert_eq!(error.key, format!("candidate.{key}"));
            let rollback = text.replace("enabled = true", "enabled = false");
            assert!(Config::parse("settings", &rollback).is_ok());
        }
    }

    #[test]
    fn a_file_without_the_new_sections_keeps_todays_behaviour() {
        let (config, unknown) = Config::parse_with_unknown("ignite.toml", MINIMAL).unwrap();
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(config.land.mode, super::LandMode::Strict);
        assert!((config.land.max_base_age_hours - 12.0).abs() < f64::EPSILON);
        assert!(config.land.recheck_on_overlap.is_empty());
        assert!(!config.land.recheck_builds);
        assert!(!config.revert.broken_build);
        assert!(config.revert.preflight_checks.is_empty());
        assert_eq!(config.repository.green, None);
    }

    #[test]
    fn the_new_sections_parse() {
        let text = MINIMAL.replace(
            "checks = \"checks\"",
            "checks = \"checks\"\ngreen = \"green\"",
        ) + "\n[land]\nmode = \"verdict\"\nmax_base_age_hours = 6\nrecheck_on_overlap = [\"lint:size\"]\nrecheck_builds = true\n\n\
             [revert]\nbroken_build = true\npreflight_checks = [\"catalog:references\"]\n";
        let (config, unknown) = Config::parse_with_unknown("ignite.toml", &text).unwrap();
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(config.repository.green.as_deref(), Some("green"));
        assert_eq!(config.land.mode, super::LandMode::Verdict);
        assert!((config.land.max_base_age_hours - 6.0).abs() < f64::EPSILON);
        assert_eq!(
            config.land.recheck_on_overlap,
            ["lint:size".parse().unwrap()]
        );
        assert!(config.land.recheck_builds);
        assert!(config.revert.broken_build);
        assert_eq!(
            config.revert.preflight_checks,
            ["catalog:references".parse().unwrap()]
        );
    }

    #[test]
    fn green_must_be_a_branch_of_its_own_and_the_base_age_positive() {
        for branch in ["staging", "master"] {
            let text = MINIMAL.replace(
                "checks = \"checks\"",
                &format!("checks = \"checks\"\ngreen = \"{branch}\""),
            );
            let error = Config::parse("ignite.toml", &text).unwrap_err();
            assert_eq!(error.key, "repository.green");
        }
        // The same ref named two ways is still the same ref.
        let text = MINIMAL.replace(
            "checks = \"checks\"",
            "checks = \"checks\"\ngreen = \"refs/heads/staging\"",
        );
        let error = Config::parse("ignite.toml", &text).unwrap_err();
        assert_eq!(error.key, "repository.green");
        let text = format!("{MINIMAL}\n[land]\nmax_base_age_hours = 0\n");
        let error = Config::parse("ignite.toml", &text).unwrap_err();
        assert_eq!(error.key, "land.max_base_age_hours");
    }

    #[test]
    fn refs_may_be_full_names_and_saved_work_has_a_prefix() {
        let (config, _) = Config::parse_with_unknown("ignite.toml", MINIMAL).unwrap();
        assert_eq!(config.repository.saved_prefix(), "ignite/");
        let text = MINIMAL
            .replace("staging = \"staging\"", "staging = \"refs/ignite/staging\"")
            .replace(
                "checks = \"checks\"",
                "checks = \"checks\"\ngreen = \"refs/ignite/green\"\n\
                 release = \"refs/ignite/release\"\nsaved = \"refs/ignite/tickets/\"",
            );
        let (config, unknown) = Config::parse_with_unknown("ignite.toml", &text).unwrap();
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(config.repository.staging, "refs/ignite/staging");
        assert_eq!(config.repository.release_branch(), "refs/ignite/release");
        assert_eq!(config.repository.saved_prefix(), "refs/ignite/tickets/");
        let error = Config::parse(
            "ignite.toml",
            &MINIMAL.replace("checks = \"checks\"", "checks = \"checks\"\nsaved = \" \""),
        )
        .unwrap_err();
        assert_eq!(error.key, "repository.saved");
    }
}
