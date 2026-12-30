//! The time of a landing that no other record explains.
//!
//! On December 26, 2026 the second pass of a landing by verdict took 1,721 seconds, and the
//! hub's records explained half a minute of it. A pass spends time on more than checks and
//! waits: it takes and resets a tree, replays commits in Git, formats and asks the hub. So while
//! a landing waits for nothing and runs no span that the gate records itself (see [`covered`]),
//! its time is charged to its current step, under the cause [`STEP`]. Each moment goes either to
//! the innermost wait or to the step, so no second is counted twice.

use std::sync::Arc;

use ignite_core::time::Timestamp;

use super::{Activity, Kind, State, current, lock};

/// The cause of time charged to a landing's step instead of a wait.
pub(crate) const STEP: &str = "step";

/// The cause of the time between a landing's last checkpoint and the daemon restoring it.
pub(crate) const INTERRUPTED: &str = "interrupted";

/// What the daemon knows from taking over the landing's verb. A surviving process can
/// run checks during the gap. The gap measures time between observations, so it cannot
/// say how much of that time the process worked or waited.
#[derive(Clone, Copy)]
pub(crate) enum LandingResume {
    Continued,
    Restarted,
}

impl LandingResume {
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Continued => "the same landing process continued across the daemon restart",
            Self::Restarted => "the landing ran again after this checkpoint gap",
        }
    }
}

/// The cause used for time spent running an express command.
pub(crate) const EXPRESS_COMMAND: &str = "express-command";
const EXPRESS_PREFIX: &str = "running express command ";

/// Keep the category in the step that travels from the verb process to the daemon.
/// The full command remains available for diagnostics.
pub(crate) fn express_command(command: &str, cores: u32) -> super::During {
    let category = if nextest_run(command) {
        "nextest-build"
    } else if command.split_whitespace().any(|word| word == "clippy") {
        "clippy"
    } else if command
        .split_whitespace()
        .any(|word| matches!(word, "fmt" | "mdformat"))
    {
        "format"
    } else {
        "other"
    };
    super::during(express_step(category, command, cores))
}

pub(crate) fn nextest_run(command: &str) -> bool {
    let is_run = |command: &str| {
        command
            .split_whitespace()
            .take(3)
            .eq(["cargo", "nextest", "run"])
    };
    is_run(command)
        || command
            .split_once(" -- ")
            .is_some_and(|(_, wrapped)| is_run(wrapped))
}

/// The original command guard restores the previous step when the process exits.
pub(crate) fn nextest_started(command: &str, cores: u32) {
    super::step(express_step("nextest-run", command, cores));
}

fn express_step(category: &str, command: &str, cores: u32) -> String {
    format!("{EXPRESS_PREFIX}[{category}] `{command}` on {cores} cores")
}

/// Older checkpoints hold the command without a category.
pub(crate) fn express_category(step: &str) -> Option<&str> {
    let rest = step.strip_prefix(EXPRESS_PREFIX)?.strip_prefix('[')?;
    Some(rest.split_once("] ")?.0)
}

pub(super) fn step_cause(step: &str) -> &'static str {
    if step.starts_with(EXPRESS_PREFIX) {
        EXPRESS_COMMAND
    } else {
        STEP
    }
}

/// The shortest interval of a step that is recorded or shown, in seconds.
pub(crate) const SHORTEST_S: f64 = 1.0;

/// Whether the time outside waits is charged to the current step.
#[derive(Default)]
pub(super) struct Coverage {
    /// A landing runs here, or its verb process last reported uncovered time.
    charges: bool,
    /// How many [`Covered`] guards are held.
    depth: u32,
}

impl Coverage {
    /// The daemon's mirror of a verb process charges nothing until the process reports: one from
    /// an older build never says when its checks run.
    pub(super) fn of(kind: &Kind, adopted: bool) -> Self {
        Self {
            charges: !adopted && matches!(kind, Kind::Verb(verb) if verb == "land"),
            depth: 0,
        }
    }

    fn open(&self) -> bool {
        self.charges && self.depth == 0
    }
}

impl State {
    /// Charges the time since the last change to the innermost wait or, in uncovered time with
    /// no wait, to the step. Call it before the waits, the step or the coverage change.
    pub(super) fn charge_tally(&mut self, now: Timestamp) {
        let step = self.shown_step().filter(|_| self.coverage.open());
        let step = step.map(|(text, _)| text.clone());
        self.waited.charge(&self.waits, step.as_deref(), now);
    }
}

/// Held while a span runs that is recorded on its own.
pub(crate) struct Covered(Option<Arc<Activity>>);

/// Marks the calling thread's work as recorded elsewhere until the guard is dropped.
#[must_use = "the span ends when the guard is dropped"]
pub(crate) fn covered() -> Covered {
    Covered(current().inspect(|activity| {
        let mut state = lock(&activity.state);
        state.charge_waits(activity.clock.now());
        state.coverage.depth += 1;
    }))
}

impl Drop for Covered {
    fn drop(&mut self) {
        if let Some(activity) = &self.0 {
            let mut state = lock(&activity.state);
            state.charge_waits(activity.clock.now());
            state.coverage.depth = state.coverage.depth.saturating_sub(1);
        }
    }
}

impl Activity {
    /// Whether time outside waits is charged to the step now, as `host-step` carries it.
    pub(crate) fn uncovered(&self) -> bool {
        lock(&self.state).coverage.open()
    }

    /// Records what a verb process reported about its uncovered time.
    pub(crate) fn report_uncovered(&self, uncovered: bool) {
        let mut state = lock(&self.state);
        state.charge_waits(self.clock.now());
        state.coverage.charges = uncovered;
    }
}

/// The calling thread's steps since `from` that no other record explains, longest first.
pub(crate) fn longest_since(from: Timestamp) -> Vec<(String, f64)> {
    let intervals = current()
        .and_then(|activity| activity.wait_intervals().remove(STEP))
        .unwrap_or_default();
    let mut by_step = std::collections::BTreeMap::<String, f64>::new();
    for step in intervals {
        let seconds = step.at.seconds_since(step.started.max(from));
        if seconds > 0.0 {
            *by_step.entry(step.what).or_default() += seconds;
        }
    }
    let mut steps: Vec<_> = by_step
        .into_iter()
        .filter(|(_, seconds)| *seconds >= SHORTEST_S)
        .collect();
    steps.sort_by(|a, b| b.1.total_cmp(&a.1));
    steps
}
