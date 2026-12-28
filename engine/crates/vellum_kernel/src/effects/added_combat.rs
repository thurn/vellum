//! The rule changes on some permanents that last for one combat phase an effect added to the turn, as
//! "Each of those creatures attacks that combat if able." does.
//!
//! Each is an entry on its permanent with the duration [`Duration::AddedCombat`], which changes
//! nothing until that phase begins. Its number ([`Payload::RuleBy`]) holds the number of the phase's
//! first step in the turn's plan beside the seat of the effect's "you" ([`number`]), since a
//! duration has no room for either. As the phase begins, the entry lasts until end of combat and
//! its number is the seat alone, as that of any other such rule change is.
//!
//! Implements: none. Keeps the Effects store's rule changes, cited where the rules read them.

use super::Payload;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::store::Duration;

/// How many of a number's low bits hold the seat.
const SEAT_BITS: u32 = 8;

/// The number of an entry about the combat phase whose first step is numbered `step`, for `you`.
/// `None` if a turn has more steps than it can name.
pub fn number(step: u32, you: Seat) -> Option<u32> {
    let seat = u32::try_from(you.index()).ok()?;
    step.checked_mul(1 << SEAT_BITS)?.checked_add(seat)
}

/// The step that `number` names.
const fn step(number: u32) -> u32 {
    number >> SEAT_BITS
}

/// The seat that `number` names.
const fn seat(number: u32) -> u32 {
    number & ((1 << SEAT_BITS) - 1)
}

/// Called only in a game with [`crate::Capability::WaitsForAddedCombat`].
impl<L: Layout> State<L> {
    /// Has each rule change that waited for the added combat phase now beginning apply until it
    /// ends ([`Duration::AddedCombat`]). One that waits for a later phase waits on.
    #[cold]
    #[inline(never)]
    pub fn begin_added_combat(&mut self) {
        let plan = &self.turn_plan;
        for entry in self.effects.entries.as_mut_slice() {
            if entry.duration == Duration::AddedCombat
                && let Payload::RuleBy(rule, by) = entry.payload
                && !plan.schedules(step(by))
            {
                entry.duration = Duration::EndOfCombat;
                entry.payload = Payload::RuleBy(rule, seat(by));
            }
        }
    }

    /// Ends the rule changes that wait for an added combat phase no longer to come, because it was
    /// skipped (see CR 614.10a). Called as the turn is about to take its next step.
    #[cold]
    #[inline(never)]
    pub fn end_skipped_combats(&mut self) {
        let plan = &self.turn_plan;
        // An entry that waits changes nothing, so no layer and no player's rules settle again.
        let _ended = self.effects.end(|e| {
            !(e.duration == Duration::AddedCombat
                && matches!(e.payload, Payload::RuleBy(_, by) if !plan.schedules(step(by))))
        });
    }
}
