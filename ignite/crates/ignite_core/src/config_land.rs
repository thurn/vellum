//! The landing, candidate and revert settings in `ignite.toml` control when a change may
//! land, when verification starts and when a round reverts a landing. Omitting these
//! settings keeps strict landings, continuous verification and no automatic reverts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Config, Os};
use crate::fleet::FleetSettings;
use crate::ids::CheckName;
use crate::inputs::path_matches;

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

/// `[land]`. Each bool is an independent `ignite.toml` switch that restores an older behavior.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct Land {
    #[serde(default)]
    pub mode: LandMode,
    /// In verdict mode, a base committed longer ago than this is rebased onto the tip and
    /// checked again before the change lands.
    #[serde(default = "default_max_base_age_hours")]
    pub max_base_age_hours: f64,
    /// Checks to run on the replayed commit when the ticket and the commits since its
    /// gated base change a common path. These should be cheap: they run before independent
    /// checks on the replay, and before the other no-build checks of a full landing gate.
    #[serde(default)]
    pub recheck_on_overlap: Vec<CheckName>,
    /// In verdict mode, when commits have landed since the gated base, run the families
    /// declared `builds = true` that the gate judged again on the replayed commit before
    /// pushing, so that two changes which each compile alone but not together are refused
    /// instead of breaking the tip. Of each family, only the checks whose inputs both the
    /// change and the commits since touch run: any other has the result of the gated commit or
    /// of the tip.
    #[serde(default)]
    pub recheck_builds: bool,
    /// In verdict mode with `recheck_builds` off, the families declared `builds = true` whose
    /// checks run again on the replayed commit for each package that both the change and the
    /// commits landed since its gated base edit. Two edits of one package can each compile alone
    /// and not together, such as the same `match` arm added twice. A replay whose sides share no
    /// package builds nothing and takes no landing tree.
    #[serde(default)]
    pub recheck_shared_packages: Vec<String>,
    /// In verdict mode, resolve a replay's conflicts in which both sides only added lines at one
    /// place; unset refuses every conflict.
    #[serde(default)]
    pub merge_additions: Option<MergeAdditions>,
    /// In verdict mode, a base older than `max_base_age_hours` is kept when the ticket tree
    /// already holds a fresh verdict for it, so that the tree is not rebased and rebuilt for
    /// age alone. `false` rebases every aged base, as before.
    #[serde(default)]
    pub keep_aged_base_with_verdict: bool,
    /// `ignite sync` without `--rebase` keeps the branch's base when no file the branch
    /// changes has changed on the integration branch since that base, so the tree's builds stay
    /// warm. `ignite land` still rebases onto the tip itself. `false` rebases on every sync, as
    /// before.
    #[serde(default)]
    pub keep_base_on_sync: bool,
    /// When a ticket's gate refused it for failures the change caused, its next landing at
    /// another commit runs those checks alone before the full gate, and refuses at once if one
    /// still fails, without building the products or starting the families the others need.
    /// Off, every landing starts the full gate.
    #[serde(default = "default_recheck_failures_first")]
    pub recheck_failures_first: bool,
}

impl Default for Land {
    fn default() -> Self {
        Self {
            mode: LandMode::default(),
            max_base_age_hours: default_max_base_age_hours(),
            recheck_on_overlap: Vec::new(),
            recheck_builds: false,
            recheck_shared_packages: Vec::new(),
            merge_additions: None,
            keep_aged_base_with_verdict: false,
            keep_base_on_sync: false,
            recheck_failures_first: default_recheck_failures_first(),
        }
    }
}

/// `[land.merge_additions]`. A replay that conflicts only in files matching `paths`, where
/// neither side removed or changed a line of the base, keeps both sides' lines, those of the
/// integration branch first. Nobody has compiled that text, so the landing runs the checks of
/// the `lint` families on it and refuses it with the conflict unless each family has one that
/// runs and every one that runs passes.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeAdditions {
    /// Path patterns, relative to the checkout's root, as in a family's `inputs`.
    pub paths: Vec<String>,
    /// The families, such as a linter and a formatter check. With none, no conflict is
    /// resolved.
    pub lint: Vec<String>,
}

impl MergeAdditions {
    /// Whether a conflict in `path` may be resolved.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        !self.lint.is_empty() && self.paths.iter().any(|p| path_matches(p, path))
    }
}

fn default_max_base_age_hours() -> f64 {
    12.0
}

fn default_recheck_failures_first() -> bool {
    true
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

/// `[train]`. The interval divides a local calendar day into equal wall-clock
/// slots. The repair window runs from the first confirmed failure.
// Each flag is a separate key of `[train]` that switches one behavior on its own; no two of them
// form a state.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Train {
    pub enabled: bool,
    pub interval_hours: u32,
    pub defer_after_minutes: u32,
    /// At the end of the repair window, switch off a failing check that no landing could be
    /// attributed to when its record has no product catch, and escalate the train at once for
    /// one that has a product catch or is protected. Off, such a failure holds the train until
    /// it is repaired or the train is escalated after six hours.
    pub switch_off_unattributed: bool,
    /// The wall time, in minutes on the verifier roster, that the checks a train generation
    /// selects by value may take. It converts to billions of instructions at the day's rate
    /// for `tip`-class commands, as `[tip] billions` does. Each check is charged its part of the
    /// start-up of the batch it runs in, since every batch of `[tip] claim_seconds` is a command
    /// that starts again. Forced checks are outside it, and
    /// every other listed check is deferred until after `master` moves. Zero requires every
    /// listed check.
    pub verify_minutes: u32,
    /// Hold a generation's repair until every canonical verifier has a verdict for every
    /// obligation: the hub accepts no repair for the generation before then, and the repair
    /// window starts then. The repair ticket is still filed at the first failure, and later
    /// failures join it. A failed build check is still repaired at once. Off, the first failure
    /// a verifier reports starts the repair.
    pub repair_after_verdicts: bool,
    /// The minutes the machine that holds a train's repair may go without a heartbeat before the
    /// hub gives the repair to another machine or the cloud, provided one of them can take it.
    /// Every other claim of a silent machine is released after two hours.
    pub repair_silent_minutes: u32,
    /// The minutes from a train's cut by which it should have promoted. Each generation's
    /// selection spends no more of `verify_minutes` than is left before it. Past it, a generation
    /// forces only builds, protected checks, checks whose own file the train edits and checks that
    /// failed at the current head; repairs start at the first failure whatever
    /// `repair_after_verdicts` says; upkeep switches off an unattributed failure without a product
    /// catch at once and files an incident for one with a catch; and the hub refuses a repair that
    /// would invalidate more than a quarter of the generation's cached verdicts. Zero sets no
    /// deadline.
    pub deadline_minutes: u32,
    /// After a train promotes, and while no train needs this platform, each canonical verifier
    /// runs the listed checks that have no verdict at the shipped `master`, the oldest newest
    /// result first, and files a regression for each failure. A train's verification preempts
    /// it between batches. Off, the checks a train deferred wait for the next train that
    /// selects them.
    pub sweep_deferred: bool,
    /// Machines besides the canonical hosts that may run a train's portable checks (those of
    /// families whose checks have no platform). The hub cuts each generation's portable
    /// obligations into batches and leases them one at a time to any canonical host or helper
    /// that asks, so the canonical host that owns a portable family is no longer the only
    /// machine that runs it. A helper may be off at any time: an unrenewed lease lapses and its
    /// batch goes back to the queue. Empty leaves every portable family to the one canonical
    /// host that owns it.
    pub helpers: Vec<String>,
}

impl Default for Train {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_hours: 6,
            defer_after_minutes: 120,
            switch_off_unattributed: false,
            verify_minutes: 0,
            repair_after_verdicts: false,
            repair_silent_minutes: 30,
            deadline_minutes: 150,
            sweep_deferred: false,
            helpers: Vec::new(),
        }
    }
}

impl Train {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Without either time limit, even costly families must list every check before promotion.
    pub fn full_validation(&self) -> bool {
        self.verify_minutes == 0 && self.deadline_minutes == 0
    }
}

impl Config {
    pub fn effective_train(&self) -> Option<&Train> {
        self.train.enabled.then_some(&self.train)
    }

    /// Whether `host` may take a train's portable batches: it is a canonical host or one of
    /// `[train] helpers`. Always false while trains are off or no helper is configured, which
    /// leaves each portable family to its one owner.
    pub fn train_helper(&self, host: &str) -> bool {
        self.effective_train().is_some_and(|train| {
            !train.helpers.is_empty()
                && (train.helpers.iter().any(|h| h.eq_ignore_ascii_case(host))
                    || self
                        .candidate_hosts()
                        .values()
                        .any(|h| h.eq_ignore_ascii_case(host)))
        })
    }

    pub(super) fn validate_train(&self) -> Result<(), (String, String)> {
        let repo = &self.repository;
        let invalid = |why: &str| ("repository.train".to_owned(), why.to_owned());
        if let Some(name) = repo.train.as_deref() {
            use crate::refname::{remote_ref, tracking_ref};

            if !custom_ref(name) {
                return Err(invalid("must name a full Git ref outside refs/heads/"));
            }
            let tracking = |branch| tracking_ref(&repo.remote, branch);
            for other in [
                Some(repo.staging.as_str()),
                Some(repo.master.as_str()),
                repo.release.as_deref(),
            ]
            .into_iter()
            .flatten()
            {
                if overlaps(name, &remote_ref(other)) || overlaps(&tracking(name), &tracking(other))
                {
                    return Err(invalid("must have its own remote and tracking refs"));
                }
            }
            // A saved branch and a custom ref can map to the same tracking ref.
            // The prefix may end in a partial name, such as "work-".
            let conflicts = |reference: &str, prefix: &str| {
                reference.starts_with(prefix) || overlaps(reference, prefix.trim_end_matches('/'))
            };
            let saved = repo.saved_prefix();
            if conflicts(name, &remote_ref(saved)) || conflicts(&tracking(name), &tracking(saved)) {
                return Err(invalid("must be separate from repository.saved"));
            }
        } else if self.train.enabled {
            return Err(invalid("is required when train.enabled is true"));
        }
        if self.train.interval_hours == 0 || !24_u32.is_multiple_of(self.train.interval_hours) {
            return Err((
                "train.interval_hours".into(),
                "must be a positive divisor of 24".into(),
            ));
        }
        if self.train.defer_after_minutes == 0 {
            return Err((
                "train.defer_after_minutes".into(),
                "must be above zero".into(),
            ));
        }
        if self.train.repair_silent_minutes == 0 {
            return Err((
                "train.repair_silent_minutes".into(),
                "must be above zero".into(),
            ));
        }
        if self.train.helpers.iter().any(|host| {
            host.trim().is_empty() || (!self.machine.is_empty() && self.machine(host).is_none())
        }) {
            return Err(("train.helpers".into(), "must name declared machines".into()));
        }
        Ok(())
    }
}

/// Git cannot store a ref beneath another ref.
fn overlaps(a: &str, b: &str) -> bool {
    let below = |child: &str, parent: &str| {
        child
            .strip_prefix(parent)
            .is_some_and(|s| s.starts_with('/'))
    };
    a == b || below(a, b) || below(b, a)
}

#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "Git forbids the exact suffix .lock in a ref component"
)]
fn custom_ref(name: &str) -> bool {
    name.starts_with("refs/")
        && !crate::refname::is_branch(name)
        && !name.ends_with('.')
        && !name.contains("..")
        && !name.contains("@{")
        && !name.contains([' ', '~', '^', ':', '?', '*', '[', '\\'])
        && !name.chars().any(char::is_control)
        && name
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"))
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
        assert!(config.land.recheck_shared_packages.is_empty());
        assert!(!config.land.keep_base_on_sync);
        assert!(config.land.recheck_failures_first);
        assert!(!config.revert.broken_build);
        assert!(config.revert.preflight_checks.is_empty());
    }

    #[test]
    fn the_new_sections_parse() {
        let text = MINIMAL.to_owned()
            + "\n[land]\nmode = \"verdict\"\nmax_base_age_hours = 6\nrecheck_on_overlap = [\"lint:size\"]\nrecheck_builds = true\nkeep_base_on_sync = true\nrecheck_failures_first = false\n\n\
             [revert]\nbroken_build = true\npreflight_checks = [\"catalog:references\"]\n";
        let (config, unknown) = Config::parse_with_unknown("ignite.toml", &text).unwrap();
        assert!(unknown.is_empty(), "{unknown:?}");
        assert_eq!(config.land.mode, super::LandMode::Verdict);
        assert!((config.land.max_base_age_hours - 6.0).abs() < f64::EPSILON);
        assert_eq!(
            config.land.recheck_on_overlap,
            ["lint:size".parse().unwrap()]
        );
        assert!(config.land.recheck_builds);
        assert!(config.land.keep_base_on_sync);
        assert!(!config.land.recheck_failures_first);
        assert!(config.revert.broken_build);
        assert_eq!(
            config.revert.preflight_checks,
            ["catalog:references".parse().unwrap()]
        );
    }

    #[test]
    fn the_removed_green_key_is_an_error_and_the_base_age_positive() {
        let text = MINIMAL.replace(
            "checks = \"checks\"",
            "checks = \"checks\"\ngreen = \"refs/ignite/green\"",
        );
        let error = Config::parse("ignite.toml", &text).unwrap_err();
        assert_eq!(error.key, "repository.green");
        assert!(error.message.contains("was removed"), "{}", error.message);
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
                "checks = \"checks\"\n\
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

    #[test]
    fn fetching_a_train_cannot_overwrite_saved_work() {
        for saved in ["a/tickets/", "refs/heads/a/tickets/", "a/tickets/T"] {
            let text = MINIMAL.replace(
                "[repository]",
                &format!("[repository]\nsaved = '{saved}'\ntrain = 'refs/a/tickets/T1'"),
            );
            assert_eq!(
                Config::parse("settings", &text).unwrap_err().key,
                "repository.train"
            );
        }
    }

    #[test]
    fn a_train_needs_its_own_ref_and_valid_limits() {
        let text = MINIMAL.replace(
            "[repository]",
            "[repository]\nrelease = 'refs/a/release'\n\
             saved = 'refs/a/tickets/'",
        ) + "\n[train]\nenabled = true\n";
        let with_ref =
            |name| text.replace("[repository]", &format!("[repository]\ntrain = '{name}'"));
        for name in [
            "",
            "master",
            "refs/heads/staging",
            "refs/a/release",
            "refs/a/tickets/T1",
            "refs/a",
            "refs/a/b..c",
            "refs/a/cut.lock",
            "refs/a.lock/cut",
        ] {
            assert_eq!(
                Config::parse("settings", &with_ref(name)).unwrap_err().key,
                "repository.train"
            );
        }
        assert_eq!(
            Config::parse("settings", &text).unwrap_err().key,
            "repository.train"
        );
        Config::parse("settings", &with_ref("refs/a/cut.LOCK")).unwrap();
        let valid = with_ref("refs/a/cut");
        for branch in ["staging", "master"] {
            for conflicting in ["refs/a/cut", "a/cut", "refs/a/cut/sub"] {
                let renamed = valid.replace(
                    &format!("{branch} = \"{branch}\""),
                    &format!("{branch} = '{conflicting}'"),
                );
                assert_eq!(
                    Config::parse("settings", &renamed).unwrap_err().key,
                    "repository.train"
                );
            }
        }
        let custom = Config::parse(
            "settings",
            &format!("{valid}interval_hours = 4\ndefer_after_minutes = 90"),
        )
        .unwrap();
        assert_eq!(custom.train.interval_hours, 4);
        assert_eq!(custom.train.defer_after_minutes, 90);
        let helped = Config::parse("settings", &format!("{valid}helpers = []\n")).unwrap();
        assert!(helped.train.helpers.is_empty());
        let error = Config::parse("settings", &format!("{valid}helpers = ['']\n")).unwrap_err();
        assert_eq!(error.key, "train.helpers");
        for (key, value) in [
            ("interval_hours", 0),
            ("interval_hours", 5),
            ("defer_after_minutes", 0),
        ] {
            let error =
                Config::parse("settings", &format!("{valid}{key} = {value}\n")).unwrap_err();
            assert_eq!(error.key, format!("train.{key}"));
        }
    }
}
