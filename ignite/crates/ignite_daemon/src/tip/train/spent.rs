//! What a train generation's selection may still spend, charged in elapsed wall time.
//!
//! The selection used to check its budget against estimated cost only. On release train 5 a
//! round selected 162,453 checks "within 60 minutes", and 77,801 of them took 1 hour 36
//! minutes. Each later round then selected against a fresh budget, and nothing measured how long
//! the train had been running.
//!
//! Now each round's budget is `min(verify_minutes, minutes left before the train's deadline)`,
//! less what the generation's earlier rounds on this platform already spent. What they spent is
//! the larger of their measured wall time and the estimated cost of the kept checks that already
//! have a verdict, which the selection charges in any case, so a round's time is never charged
//! twice. The verifier remembers each round's wall time and the estimated cost of the checks it
//! ran, and later rounds of the generation multiply every estimate by the ratio of the two. The
//! ratio only ever grows estimates: an underestimate shrinks later selections instead of
//! overrunning, while a round that ran faster than estimated leaves them as they were.
//!
//! The first round of a generation starts from the ratio last measured on the platform, in an
//! earlier generation or an earlier train, until its own rounds are large enough to measure.
//! Starting each generation at 1 let the first round of trains 5 and 6 select about 188,000
//! macOS checks "within 60 minutes" when their checks took three to eight times their estimates.
//! The hub keeps a selected check required for the rest of the generation, so those first
//! generations ran 2 to 6.6 hours instead of the hour the budget allowed.
//!
//! A new generation on the same head (an operator's recut, or a publication that changed what a
//! train needs) keeps the whole record, wall time included: the train is no nearer its deadline
//! for having restarted, so the new generation's rounds are charged what the earlier ones spent.
//! Release train 7's generation 2 began on an unchanged head after 74 minutes of verification,
//! and its first round selected as if no time had passed ("0 used by earlier rounds"). A repair
//! that moves the head starts a new record.

use ignite_core::config::Os;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Pin;
use serde::{Deserialize, Serialize};

use super::super::TipVerifier;
use super::super::candidate::Selected;
use crate::server::Context;

/// Below this many estimated seconds, a round is too small to measure the estimates by.
const MIN_ESTIMATED_SECONDS: f64 = 60.0;

/// The largest factor estimates are scaled by, so that one round that waited on something other
/// than its checks (a build, a lost lease) cannot leave the rest of the generation no budget.
const MAX_RATIO: f64 = 8.0;

/// The wall time and estimated cost of a generation's rounds on one platform so far. It is
/// kept in the verifier's saved memory, because each round runs in its own process.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(in crate::tip) struct Spent {
    pin: Pin,
    platform: Os,
    /// The wall seconds the rounds took, from claim to report.
    wall_seconds: f64,
    /// The roster wall seconds the selection estimated for the checks the rounds ran.
    estimated_seconds: f64,
    /// The ratio measured on this platform before this generation, which its rounds use until
    /// they are large enough to measure their own. A memory saved before this field reads as 1.
    #[serde(default = "no_ratio")]
    prior: f64,
}

fn no_ratio() -> f64 {
    1.0
}

impl Spent {
    /// The ratio of measured to estimated time, at least 1 and at most [`MAX_RATIO`]. Until the
    /// generation's rounds are large enough to measure, the ratio measured before it.
    fn ratio(&self) -> f64 {
        if self.estimated_seconds < MIN_ESTIMATED_SECONDS || self.wall_seconds <= 0.0 {
            return self.prior.clamp(1.0, MAX_RATIO);
        }
        (self.wall_seconds / self.estimated_seconds).clamp(1.0, MAX_RATIO)
    }
}

/// What the earlier rounds of a generation spent on one platform, as the selection uses it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::tip) struct Earlier {
    /// Their wall seconds.
    pub wall_seconds: f64,
    /// The factor every estimate is multiplied by.
    pub ratio: f64,
}

/// What a round may spend, and why, for its selection line.
pub(in crate::tip) struct Budget {
    /// The roster wall seconds the kept and value-selected checks may take.
    pub seconds: f64,
    verify_minutes: u32,
    /// Minutes left before the deadline, or `None` with no deadline.
    left: Option<f64>,
    earlier: Earlier,
}

impl Budget {
    /// The budget of a round at `now`, after `earlier` rounds of the generation, whose kept
    /// checks with a verdict the selection charges `ran_before` seconds for itself.
    pub fn new(
        verify_minutes: u32,
        deadline: Option<Timestamp>,
        now: Timestamp,
        earlier: Earlier,
        ran_before: f64,
    ) -> Self {
        let charged = (earlier.wall_seconds - ran_before).max(0.0);
        Self {
            seconds: window_seconds(verify_minutes, deadline, now, charged),
            verify_minutes,
            left: deadline.map(|at| at.seconds_since(now).max(0.0) / 60.0),
            earlier,
        }
    }
}

impl std::fmt::Display for Budget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.left.is_some_and(|left| left <= 0.0) {
            return write!(f, "past the train's deadline, so none by value");
        }
        write!(
            f,
            "the rest within {:.0} of {} minutes: {:.0} used by earlier rounds, ",
            self.seconds / 60.0,
            self.verify_minutes,
            self.earlier.wall_seconds / 60.0
        )?;
        match self.left {
            Some(left) => write!(f, "{left:.0} before the deadline")?,
            None => write!(f, "no deadline")?,
        }
        write!(f, ", estimates scaled by {:.2}", self.earlier.ratio)
    }
}

/// The roster wall seconds a round may spend: `verify_minutes`, or the seconds left before the
/// deadline if fewer, less `charged`, which is what earlier rounds spent beyond the kept checks
/// the selection charges itself. Never below zero.
fn window_seconds(
    verify_minutes: u32,
    deadline: Option<Timestamp>,
    now: Timestamp,
    charged: f64,
) -> f64 {
    let window = f64::from(verify_minutes) * 60.0;
    let left = deadline.map_or(window, |at| at.seconds_since(now).max(0.0));
    (window.min(left) - charged).max(0.0)
}

/// Whether `a` and `b` verify the same head of the same train, in any generation.
fn same_head(a: &Pin, b: &Pin) -> bool {
    a.train == b.train && a.head == b.head
}

impl TipVerifier {
    /// What the earlier rounds at `pin`'s head spent on `platform`, in its generation or an
    /// earlier one. A head with no round yet has spent nothing, and scales its estimates by the
    /// ratio last measured on the platform.
    pub(in crate::tip) fn earlier_rounds(&self, pin: &Pin, platform: Os) -> Earlier {
        match self
            .train_spent
            .as_ref()
            .filter(|spent| spent.platform == platform)
        {
            Some(spent) if same_head(&spent.pin, pin) => Earlier {
                wall_seconds: spent.wall_seconds,
                ratio: spent.ratio(),
            },
            Some(spent) => Earlier {
                wall_seconds: 0.0,
                ratio: spent.ratio(),
            },
            None => Earlier {
                wall_seconds: 0.0,
                ratio: 1.0,
            },
        }
    }

    /// Adds the round that started at `started_at` to its head's record, and saves it. A round
    /// on another head or platform starts a new record, which keeps the ratio the previous one
    /// measured on the same platform as its prior.
    pub(in crate::tip) fn note_train_spent(
        &mut self,
        ctx: &Context,
        selected: &Selected,
        started_at: Timestamp,
    ) {
        let (Some(pin), None, Some(platform), Some(attempt)) = (
            &selected.pin,
            &selected.recovery,
            self.canonical_platform(ctx),
            self.train.as_ref(),
        ) else {
            return;
        };
        let wall = ctx.clock.now().seconds_since(started_at).max(0.0);
        let estimated = attempt.estimated_seconds;
        if let Some(spent) = self
            .train_spent
            .as_mut()
            .filter(|spent| same_head(&spent.pin, pin) && spent.platform == platform)
        {
            spent.pin = pin.clone();
            spent.wall_seconds += wall;
            spent.estimated_seconds += estimated;
        } else {
            let prior = self
                .train_spent
                .as_ref()
                .filter(|spent| spent.platform == platform)
                .map_or(1.0, Spent::ratio);
            self.train_spent = Some(Spent {
                pin: pin.clone(),
                platform,
                wall_seconds: wall,
                estimated_seconds: estimated,
                prior,
            });
        }
        self.save(ctx);
    }
}

impl super::Attempt {
    /// The checks required because they failed, before the deadline and past it: failures at
    /// this head, failures of the train's earlier generations, and the original failures of
    /// replacements for excluded landings, whose pass the hub needs before it credits them.
    ///
    /// Past the deadline, failures of earlier generations used to be deferred. A repair moves
    /// the train to a new head, where none of them has failed yet, so a repair of one failure
    /// let the train ship with all the others. On December 22 release train 27 failed an oracle
    /// check and two Rust checks. Its second generation carried the repair of the Rust checks,
    /// passed its deadline and shipped without running the oracle check, and train 28 then
    /// failed it.
    pub(in crate::tip) fn forced_failures<'a>(
        &'a self,
        evidence: &'a ignite_core::tipround::shared::train::Evidence,
    ) -> std::collections::HashSet<&'a ignite_core::ids::CheckName> {
        evidence
            .failed
            .iter()
            .chain(&self.rechecks)
            .map(|key| &key.check)
            .chain(&self.earlier_failures)
            .collect()
    }

    /// Records the roster wall seconds the selection estimated for `ran`, the checks this round
    /// runs, at `rate` billions a second.
    pub(in crate::tip) fn estimate_run<'a>(
        &mut self,
        rate: f64,
        ran: impl Iterator<Item = &'a ignite_core::ids::CheckName>,
    ) {
        let billions: f64 = ran.filter_map(|check| self.estimates.get(check)).sum();
        self.estimated_seconds = billions / rate;
    }
}

#[cfg(test)]
#[expect(clippy::float_cmp, reason = "the arithmetic is exact in these cases")]
mod tests {
    use super::*;

    fn spent(wall_seconds: f64, estimated_seconds: f64) -> Spent {
        Spent {
            pin: Pin {
                train: ignite_core::tipround::shared::train::TrainId(1),
                generation: 1,
                head: "aaaa".parse().unwrap(),
            },
            platform: Os::Linux,
            wall_seconds,
            estimated_seconds,
            prior: 1.0,
        }
    }

    #[test]
    fn estimates_grow_by_the_measured_ratio_and_never_shrink() {
        assert_eq!(spent(1200.0, 600.0).ratio(), 2.0);
        assert_eq!(spent(300.0, 600.0).ratio(), 1.0, "faster than estimated");
        assert_eq!(spent(60_000.0, 600.0).ratio(), MAX_RATIO);
        assert_eq!(spent(1200.0, 30.0).ratio(), 1.0, "too small to measure");
        let carried = Spent {
            prior: 3.0,
            ..spent(1200.0, 30.0)
        };
        assert_eq!(carried.ratio(), 3.0, "too small: the prior");
        let measured = Spent {
            prior: 3.0,
            ..spent(1200.0, 600.0)
        };
        assert_eq!(
            measured.ratio(),
            2.0,
            "its own measurement replaces the prior"
        );
    }

    #[test]
    fn a_round_spends_the_smaller_of_its_minutes_and_the_time_left_less_what_was_charged() {
        let now = Timestamp::from_millis(0);
        let deadline = Some(now.plus_seconds(20.0 * 60.0));
        assert_eq!(window_seconds(60, None, now, 0.0), 3600.0);
        assert_eq!(window_seconds(60, None, now, 600.0), 3000.0);
        assert_eq!(window_seconds(60, deadline, now, 600.0), 600.0);
        assert_eq!(window_seconds(60, deadline, now, 1800.0), 0.0);
        let past = now.plus_seconds(3600.0);
        assert_eq!(window_seconds(60, deadline, past, 0.0), 0.0);
    }
}
