//! `throw`: a card is thrown onto a mat of permanents. The mat covers the table for the step and
//! nothing on the table moves, so the step writes nothing: the client asks `Show::throw_at` which
//! throw is under way and draws the throw screen's own mat and flight for it
//! (`game_hud::prompts::throw`). A player who has just thrown the card has watched it land, so
//! the step takes no time on their screen (`Show::saw_throw`).

use vellum_protocol::protocol::{ObjectId, ObjectView};
use vellum_protocol::script::{Act, Script, StepTiming, Verb};
use vellum_protocol::throw::Release;

use super::{Interval, StepIn, StepOut};
use crate::beat::Laid;
use crate::play::compile::{bit, nanoseconds};

pub const BUILT: bool = true;

pub const fn play(_: &StepIn<'_>, _: &mut StepOut<'_>) {}

/// A throw a script tells, while its step plays.
#[derive(Clone, Copy, Debug)]
pub struct Throwing<'a> {
    /// The card thrown.
    pub object: &'a ObjectView,
    /// The permanents on the mat, in the order of its cells.
    pub mat: &'a [ObjectId],
    pub release: Release,
    /// When the step plays, on the script's clock.
    pub over: Interval,
    /// The time on that clock.
    pub now: u64,
}

/// Each throw of `script`, whose steps are laid out as `laid` and are of `verbs` (`bit`), and
/// when its step plays. A script with no throw is not searched.
pub(crate) fn throws<'a>(
    script: &'a Script,
    laid: &'a [Laid],
    verbs: u32,
) -> impl Iterator<Item = (&'a Act, Interval)> {
    (verbs & bit(Verb::Throw) != 0)
        .then(|| script.beats.iter().flatten().zip(laid))
        .into_iter()
        .flatten()
        .filter(|(step, _)| matches!(step.act, Act::Throw { .. }))
        .map(|(step, laid)| {
            let over = Interval {
                from: nanoseconds(laid.from),
                to: nanoseconds(laid.to),
            };
            (&step.act, over)
        })
}

/// `timings` with no time for the first throw of `script` released as `seen` was, or none if
/// the script has no such throw.
pub(crate) fn without(
    script: &Script,
    timings: &[StepTiming],
    seen: Release,
) -> Option<Vec<StepTiming>> {
    let step = script
        .beats
        .iter()
        .flatten()
        .position(|step| matches!(step.act, Act::Throw { release, .. } if release == seen))?;
    let mut timings = timings.to_vec();
    let timing = timings.get_mut(step)?;
    timing.duration = 0.0;
    timing.alone = false;
    Some(timings)
}
