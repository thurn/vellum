//! Verification and upkeep settings shared by the hub and the daemons.

use serde::{Deserialize, Serialize};

fn default_tip_seconds() -> f64 {
    300.0
}

/// How tip verification divides a round's checks into claims (see "How long a round takes" in
/// `docs/ignite.md`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tip {
    /// The measured work one claim holds, in CPU seconds: a family's checks are cut into
    /// batches whose recorded costs add up to about this much.
    pub claim_seconds: f64,
    /// Seconds of running checks, at the rate `tip`-class check commands achieve, that a round
    /// spends on the best-scored checks before `master` moves. The rest run afterwards.
    #[serde(default = "default_tip_seconds")]
    pub seconds: f64,
    /// When set, the budget in billions of instructions, which replaces `seconds`. Seconds
    /// convert at the hub's daily rate for `tip`-class commands, so the same tip got a larger
    /// or smaller budget, and so a different selection, from one day to the next.
    #[serde(default)]
    pub billions: Option<f64>,
    /// Minutes after the oldest landing past `master` from which `master` counts as held back.
    /// A round started while it is held runs every selected family even after a failure, and
    /// then the checks past the budget, so one round reports every failure it can find.
    #[serde(default = "default_tip_held_minutes")]
    pub held_minutes: f64,
}

impl Tip {
    /// The budget in billions of instructions, with `seconds` converted at `rate`.
    pub fn budget_billions(&self, rate: f64) -> f64 {
        self.billions.unwrap_or(self.seconds * rate)
    }
}

impl Default for Tip {
    fn default() -> Self {
        Self {
            claim_seconds: 60.0,
            seconds: default_tip_seconds(),
            billions: None,
            held_minutes: default_tip_held_minutes(),
        }
    }
}

/// How check commands share a tree's build outputs (`[checks]` in `ignite.toml`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckOutputs {
    /// Resources inside which a family's adapter compiles, such as a virtual machine guest that
    /// builds in its own target directory. A `compiles_in_adapter` family that holds one of these
    /// never writes the tree's build outputs, so its commands lock only the products it `needs`,
    /// as any other family's do. Otherwise its commands hold every product in the tree
    /// exclusively for as long as they run, and no build or other check can use the tree
    /// meanwhile. Empty restores that for every family.
    pub compile_inside: Vec<String>,
}

impl CheckOutputs {
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.compile_inside.is_empty()
    }

    /// Whether a family that holds `resources` compiles only inside one of them.
    #[must_use]
    pub fn compiles_inside(&self, resources: &[String]) -> bool {
        resources
            .iter()
            .any(|resource| self.compile_inside.contains(resource))
    }
}

fn default_tip_held_minutes() -> f64 {
    30.0
}

/// Default delay before upkeep freezes ordinary landings when `master` falls behind `staging`.
pub const DEFAULT_FREEZE_AFTER_HOURS: f64 = 6.0;

/// Hard ceiling on `[rules] freeze_after_hours`, so a repository edit cannot disable the freeze
/// by setting an unbounded delay.
pub const MAX_FREEZE_AFTER_HOURS: f64 = 24.0;

/// How the improvement rules file tickets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// In candidate mode, allow upkeep to freeze ordinary landings when promotion stalls.
    /// The fleet setting can still disable it. Manual emergencies apply independently.
    pub auto_freeze: bool,
    /// Rules whose findings show on the dashboard and file no ticket, such as one that
    /// compares model tiers, because that choice stays with people.
    pub report_only: Vec<String>,
    /// Checks that stay on when upkeep files a remedy, each a family (`clippy`) or a whole
    /// check name (`family:name`). The `never-caught` rule also skips these checks.
    pub protected: Vec<String>,
    /// Extra protected names while the original gate is active.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rollback_protected: Vec<String>,
    /// How many hours the oldest landing on `staging` that `master` lacks may wait before upkeep
    /// freezes ordinary landings across the fleet (the hub's `upkeep::freeze`). Must be above
    /// zero and at most [`MAX_FREEZE_AFTER_HOURS`].
    #[serde(default = "default_freeze_after_hours")]
    pub freeze_after_hours: f64,
    /// Families whose checks hold a measured cost under a limit, such as instruction counts.
    /// A fix that brings one back under its limit is a performance fix, not a defect caught,
    /// so the rule that switches off unproven checks holding `master` back does not count it.
    #[serde(default)]
    pub budgets: Vec<String>,
    /// Checks that judge whether other tests are strong enough, each a family or a whole check
    /// name, such as the card mutation check, which fails when no scenario tells a card from a
    /// changed copy of it. Its fix is a new scenario or a listed exception, never a change a
    /// player could see, so like [`Rules::budgets`] its fixes are not defects caught.
    #[serde(default)]
    pub adequacy: Vec<String>,
    /// Defer a failing check with no record of a real defect as soon as tip verification has
    /// filed its regression, rather than after it has held `master` back for an hour: the round
    /// files the regression before any culprit search, and upkeep switches the check off at once.
    #[serde(default)]
    pub defer_unproven: bool,
}

impl Default for Rules {
    fn default() -> Self {
        let names = |list: &[&str]| list.iter().map(|&name| name.to_owned()).collect();
        Self {
            auto_freeze: true,
            freeze_after_hours: default_freeze_after_hours(),
            report_only: names(&["tier-gap"]),
            protected: names(&["app", "ui-smoke", "clippy", "pyre", "ui-types", "source"]),
            rollback_protected: Vec::new(),
            budgets: Vec::new(),
            adequacy: Vec::new(),
            defer_unproven: false,
        }
    }
}

/// Upkeep freezes landings after six hours unless a configuration tunes the delay.
const fn default_freeze_after_hours() -> f64 {
    DEFAULT_FREEZE_AFTER_HOURS
}

impl Rules {
    /// [`Rules::freeze_after_hours`] in seconds.
    pub fn freeze_after_seconds(&self) -> f64 {
        self.freeze_after_hours * 3600.0
    }
    /// Whether `[rules] protected` names `check` itself. A release train forces only these: an
    /// entry that names a family protects its checks from being switched off, but forcing every
    /// check of it made train 8 require all 25,088 `oracle` checks whatever their value.
    pub fn protects_by_name(&self, check: &str) -> bool {
        self.protected.iter().any(|entry| entry == check)
    }
    /// Whether `check`, named `family:name`, is protected by its own name or its family's.
    pub fn is_protected(&self, check: &str) -> bool {
        let family = check.split_once(':').map_or(check, |(family, _)| family);
        self.protected
            .iter()
            .any(|entry| entry == check || entry == family)
    }

    /// Whether `check` belongs to one of the [`Rules::budgets`] families.
    pub fn is_budget(&self, check: &str) -> bool {
        let family = check.split_once(':').map_or(check, |(family, _)| family);
        self.budgets.iter().any(|entry| entry == family)
    }

    /// Whether a product fix of `check` says nothing about a defect it caught: a check in one
    /// of the [`Rules::budgets`] families, or one named by [`Rules::adequacy`] by its own name
    /// or its family's.
    pub fn fixes_catch_no_defect(&self, check: &str) -> bool {
        let family = check.split_once(':').map_or(check, |(family, _)| family);
        self.is_budget(check)
            || self
                .adequacy
                .iter()
                .any(|entry| entry == check || entry == family)
    }
}
