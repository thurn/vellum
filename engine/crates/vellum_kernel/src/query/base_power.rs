//! A creature's base power, which the layers keep before counters and other changes apply.
//!
//! Implements: CR 208.4b

use crate::derive::Rederive;
use crate::layout::{Layout, Queue as _, Table as _};
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The base power of the object in `slot` ([CR 208.4b]): "These effects see that creature’s
    /// characteristics after applying any characteristic-defining abilities and abilities that set
    /// power and/or toughness, ignoring any effects and counters that modify power and/or toughness
    /// without setting them." So it is a permanent's power as the effects of layers 7a and 7b left
    /// it, before those of 7c and its counters add to it and those of 7d switch it (see CR 613.4).
    /// Off the battlefield no counter or effect of layer 7c changes an object, and it is
    /// [`State::power`].
    ///
    /// # Panics
    ///
    /// For a permanent in a game with no card that reads a base power, and, in debug builds, while
    /// the layer results are stale.
    ///
    /// [CR 208.4b]: https://yawgatog.com/resources/magic-rules/#R2084b
    #[cold]
    #[inline(never)]
    pub fn base_power(&self, t: &GameTable, slot: L::Slot) -> L::Pt {
        let Some(i) = self.battlefield_position(slot) else {
            return self.power(t, slot);
        };
        debug_assert!(!self.is_derived_stale(), "base power read while dirty");
        debug_assert!(t.can(Capability::ReadsBasePower));
        self.base_powers.as_slice()[i]
    }

    /// Gives the tokens just split off the stack at battlefield position `from`, last on the
    /// battlefield, the base power the stack has: the split marks no layer result stale. Nothing
    /// in a game with no card that reads one.
    pub(crate) fn split_base_power(&mut self, from: usize) {
        if let Some(&power) = self.base_powers.as_slice().get(from) {
            self.base_powers.push_bounded(power);
        }
    }

    /// Takes out the base power of the token that was at battlefield position `at` and has joined
    /// another's stack, which marks no layer result stale. Nothing in a game with no card that
    /// reads one.
    pub(crate) fn merge_base_power(&mut self, at: usize) {
        if at < self.base_powers.len() {
            self.base_powers.remove(at);
        }
    }
}

impl<L: Layout> Rederive<'_, L> {
    /// Keeps the power each permanent has so far as its base power ([`State::base_power`]). The
    /// layers call it between 7b and 7c, in a game with a card that reads one.
    pub fn keep_base_powers(&mut self) {
        let s = self.state_mut();
        let powers = s.derived.as_slice()[..s.battlefield.len()].iter();
        s.base_powers.clear();
        for row in powers {
            // As many as the permanents, and the battlefield has the same capacity.
            s.base_powers.push_bounded(row.power);
        }
    }
}
