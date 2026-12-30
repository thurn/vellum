//! Which abilities with an activation limit an object has used: this turn, or since it came to
//! be.
//!
//! Implements: none. Names each ability the memos keep a use of, however it was lent.
//!
//! A lent ability is named by its donor and by which of the donor's abilities it is, and not by
//! its place among the abilities lent now, since donors come and go between two uses. One that
//! came through other permanents that lend, as a creature has an ability from a second creature
//! that has it from a third, is named by all of them too: the borrower may also have the same
//! ability straight from its donor or by another way, and each is an ability of its own with its
//! own limit.

use vellum_card::{Limit, ObjectAbility};

use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::memos::{AbilityKey, Memo};
use crate::state::{GRANTS, State};
use crate::table::GameTable;

/// The name of one ability of an object: one key, or for a loan that came through other
/// permanents, a key for its donor and each of them and then one that ends the name
/// ([`AbilityKey::step`], [`AbilityKey::end`]).
type Name<L> = <L as Layout>::Queue<AbilityKey<L>, { GRANTS + 2 }>;

impl<L: Layout> State<L> {
    /// Whether the object in `slot` has used `ability`, one it has now, this turn.
    #[inline]
    pub fn used_this_turn(&self, t: &GameTable, slot: L::Slot, ability: ObjectAbility) -> bool {
        if let ObjectAbility::Lent(row, k) = ability {
            self.memos_name_uses(slot, false, self.lent_name(t, row, k).as_slice()) > 0
        } else {
            self.ability_used_this_turn(slot, AbilityKey::of(ability))
        }
    }

    /// How many times this turn the object in `slot` used `ability`, one it has now: 0 or 1, or 2
    /// for a boast ability that an effect let its creature activate again
    /// ([`vellum_card::PermanentRule::BoastTwice`]), or up to 2 or 3 for one that may be activated so
    /// often each turn ([`Limit::TwiceEachTurn`], [`Limit::ThriceEachTurn`]), or as many as an amount
    /// allowed ([`Limit::EachTurnUpToAmount`]).
    #[cold]
    #[inline(never)]
    pub fn uses_this_turn(&self, t: &GameTable, slot: L::Slot, ability: ObjectAbility) -> u64 {
        self.memos_name_uses(slot, false, self.name_of(t, ability).as_slice())
    }

    /// How many more times this turn the object in `slot` may activate `ability`, one it has now
    /// that `limit` limits to a number of activations each turn ([`Limit::most_activations`]). `None`
    /// for any other limit.
    #[cold]
    #[inline(never)]
    pub fn uses_left_this_turn(
        &self,
        t: &GameTable,
        slot: L::Slot,
        limit: Limit,
        ability: ObjectAbility,
    ) -> Option<u64> {
        let most = u64::from(limit.most_activations()?);
        Some(most.saturating_sub(self.uses_this_turn(t, slot, ability)))
    }

    /// Whether the object in `slot` has used `ability`, one it has now that can be activated only
    /// once, since the object came to be.
    #[inline]
    pub fn used_once(&self, t: &GameTable, slot: L::Slot, ability: ObjectAbility) -> bool {
        if let ObjectAbility::Lent(row, k) = ability {
            self.memos_name_uses(slot, true, self.lent_name(t, row, k).as_slice()) > 0
        } else {
            self.ability_used_once(slot, AbilityKey::of(ability))
        }
    }

    /// How many times the object in `slot` used `ability`, one it has now that can be activated
    /// only once: more than one where an effect let it be activated again.
    #[cold]
    #[inline(never)]
    pub fn uses_of_once(&self, t: &GameTable, slot: L::Slot, ability: ObjectAbility) -> u64 {
        self.memos_name_uses(slot, true, self.name_of(t, ability).as_slice())
    }

    /// Records the use of `ability`, one that the object in `slot` has now and that `limit`
    /// limits, as its activation begins, so that a second activation is not offered while the
    /// first is on the stack: for the turn, or for the object's life for an exhaust or power-up
    /// ability (see [CR 702.177b]): "Such an effect allows that action only if you haven't begun
    /// to activate an exhaust ability this turn."
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    ///
    /// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
    #[cold]
    #[inline(never)]
    pub fn mark_limited_use(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        limit: Limit,
        ability: ObjectAbility,
    ) -> Result<(), Full> {
        let once = limit.is_once();
        // One activated again, as an effect may allow (see CR 702.177b), has its memo.
        // Each use of a power-up ability has a memo, which [`State::uses_of_once`] counts.
        if once && limit != Limit::PowerUp && self.used_once(t, slot, ability) {
            return Ok(());
        }
        // A second boast, as an effect may allow, has memos of its own ([`State::uses_this_turn`]),
        // and so has each further use of an ability that allows more than one.
        debug_assert!(
            once || limit == Limit::Boast
                || matches!(limit, Limit::EachTurnUpToAmount)
                || (matches!(limit, Limit::TwiceEachTurn | Limit::ThriceEachTurn)
                    && self.uses_left_this_turn(t, slot, limit, ability) > Some(0))
                || !self.used_this_turn(t, slot, ability)
        );
        for &key in self.name_of(t, ability).as_slice() {
            let memo = if once {
                Memo::AbilityUsedOnce(key)
            } else {
                Memo::AbilityUsedThisTurn(key)
            };
            self.remember(slot, memo)?;
        }
        Ok(())
    }

    /// The name of `ability`, one that an object has now.
    fn name_of(&self, t: &GameTable, ability: ObjectAbility) -> Name<L> {
        if let ObjectAbility::Lent(row, k) = ability {
            return self.lent_name(t, row, k);
        }
        let mut name: Name<L> = Default::default();
        name.push_bounded(AbilityKey::of(ability));
        name
    }

    /// The name of the `k`th ability that the row `row` of the table of grants lends.
    #[cold]
    #[inline(never)]
    fn lent_name(&self, t: &GameTable, row: u8, k: u8) -> Name<L> {
        self.read_lent(t, usize::from(row), k, |loan| {
            let mut name: Name<L> = Default::default();
            // A card away from the battlefield lends an ability of its own.
            let has = loan.has.unwrap_or({
                let (_, _, printed, _) = loan.lent;
                match printed {
                    vellum_card::FaceAbility::Own(i) => ObjectAbility::Own(i),
                    vellum_card::FaceAbility::Grant(i) => ObjectAbility::Granted(i.get()),
                }
            });
            if loan.through.is_none() && loan.nth == 0 {
                name.push_bounded(AbilityKey::lent_by(loan.donor, has));
                return name;
            }
            // Each step reads an earlier row than the one before it, and each effect counted in
            // `nth` wrote a row too, so the name has room. A resolved effect that lends a card
            // names it once more than a static ability would, and each later one once more again,
            // which no way through permanents does.
            for _ in 0..=loan.nth {
                name.push_bounded(AbilityKey::step(loan.donor));
            }
            let mut through = loan.through;
            while let Some(step) = through {
                name.push_bounded(AbilityKey::step(step.slot));
                through = step.next;
            }
            name.push_bounded(AbilityKey::end(has));
            name
        })
        .unwrap_or_else(|| {
            let mut name: Name<L> = Default::default();
            name.push_bounded(AbilityKey::of(ObjectAbility::Lent(row, k)));
            name
        })
    }
}
