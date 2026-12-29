//! A creature's base power and base toughness, which the layers keep before counters and other
//! changes apply.
//!
//! Implements: CR 208.4b

use vellum_card::{Comparison, Stat};

use crate::derive::Rederive;
use crate::layout::{Layout, Number as _, Queue as _, Table as _};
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
    /// For a permanent in a game with no card that reads a base power or toughness, and, in debug
    /// builds, while the layer results are stale.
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
        self.base_pt.as_slice()[i].0
    }

    /// The base toughness of the object in `slot` (see CR 208.4b): toughness as layers 7a and 7b
    /// left it, before modifiers, counters or switches (see CR 613.4). Off the battlefield it is
    /// [`State::toughness`].
    ///
    /// # Panics
    ///
    /// For a permanent in a game with no card that reads a base power or toughness, and, in debug
    /// builds, while the layer results are stale.
    #[cold]
    #[inline(never)]
    pub fn base_toughness(&self, t: &GameTable, slot: L::Slot) -> L::Pt {
        let Some(i) = self.battlefield_position(slot) else {
            return self.toughness(t, slot);
        };
        debug_assert!(!self.is_derived_stale(), "base toughness read while dirty");
        debug_assert!(t.can(Capability::ReadsBasePower));
        self.base_pt.as_slice()[i].1
    }

    /// Gives the tokens just split off the stack at battlefield position `from`, last on the
    /// battlefield, the base power and toughness the stack has: the split marks no layer result
    /// stale. Nothing in a game with no card that reads them.
    pub(crate) fn split_base_power(&mut self, from: usize) {
        if let Some(&pt) = self.base_pt.as_slice().get(from) {
            self.base_pt.push_bounded(pt);
        }
    }

    /// Takes out the base power and toughness of the token that was at battlefield position `at`
    /// and has joined another's stack, which marks no layer result stale. Nothing in a game with
    /// no card that reads them.
    pub(crate) fn merge_base_power(&mut self, at: usize) {
        if at < self.base_pt.len() {
            self.base_pt.remove(at);
        }
    }

    /// The base power recorded for `slot` as it leaves the battlefield (see CR 208.4b, see CR
    /// 608.2h). Falls back to `power` in games with no card that reads base power or off the
    /// battlefield.
    pub(crate) fn last_known_base_power(&self, slot: L::Slot, power: L::Pt) -> L::Pt {
        self.battlefield_position(slot)
            .and_then(|i| self.base_pt.as_slice().get(i))
            .map_or(power, |&(base, _)| base)
    }
}

impl<L: Layout> Rederive<'_, L> {
    /// Keeps the power and toughness each permanent has so far as its base values
    /// ([`State::base_power`], [`State::base_toughness`]). The layers call it between 7b and 7c,
    /// in a game with a card that reads them.
    pub fn keep_base_powers(&mut self) {
        let s = self.state_mut();
        let rows = s.derived.as_slice()[..s.battlefield.len()].iter();
        s.base_pt.clear();
        for row in rows {
            // As many as the permanents, and the battlefield has the same capacity.
            s.base_pt.push_bounded((row.power, row.toughness));
        }
    }

    /// Whether the permanent at battlefield index `i` matches a numeric stat filter evaluated
    /// during layer application: mana value (at most `n`) or, once [`Self::keep_base_powers`] has
    /// run after layer 7b, base power or base toughness.
    pub fn layer_stat_matches(
        &self,
        t: &GameTable,
        i: usize,
        stat: Stat,
        cmp: Comparison,
        n: i8,
    ) -> bool {
        match (stat, cmp) {
            (Stat::ManaValue, Comparison::AtMost | Comparison::AtLeast | Comparison::Equal) => cmp
                .holds_wide(
                    i64::try_from(self.mana_value(t, self.battlefield()[i])).unwrap_or(i64::MAX),
                    i64::from(n),
                ),
            (Stat::BasePower, _) => {
                debug_assert!(t.can(Capability::ReadsBasePower));
                cmp.holds_wide(self.base_pt.as_slice()[i].0.to_i64(), i64::from(n))
            }
            (Stat::BaseToughness, _) => {
                debug_assert!(t.can(Capability::ReadsBasePower));
                cmp.holds_wide(self.base_pt.as_slice()[i].1.to_i64(), i64::from(n))
            }
            _ => false,
        }
    }
}
