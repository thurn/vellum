//! Rule changes for a player that leave some permanents alone: "Only creatures in the pile of
//! their choice can attack this turn." is about every creature of that player but those of the
//! pile. One entry keeps the player and the pile together, since an empty pile still stops every
//! creature, and a permanent that arrives later is in no pile.
//!
//! The pile is a locked-in set ([`super::sets`]). An empty set is a free place in that table, so an
//! entry whose last permanent has left keeps none.
//!
//! Implements: none. A store of the rule changes that `vellum_rules` applies.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Queue as _};
use crate::reference::{Permanent, Permanents};
use crate::rule_changes::{RuleId, Rules};
use crate::state::{State, Zone};
use crate::store::Duration;

use super::{Affects, ContinuousEffect, Effects, Kinds, LockedIn, Payload};

impl<L: Layout> Effects<L> {
    /// Leaves each rule change whose permanents have all left with no set of them.
    #[cold]
    #[inline(never)]
    pub(super) fn drop_empty_sets_of_rules(&mut self) {
        for e in self.entries.as_mut_slice() {
            if let Payload::RuleAmong(_, set, _) = &mut e.payload
                && set.is_some_and(|set| self.sets.members(set).is_empty())
            {
                *set = None;
            }
        }
    }

    /// Whether the set of a rule change has members, all of them on the battlefield, and is its alone.
    pub(super) fn check_set_of_rule(
        &self,
        s: &State<L>,
        set: LockedIn<L>,
    ) -> Result<(), Violation> {
        let members = self.sets.members(set);
        let named = |e: &&ContinuousEffect<L>| {
            e.affected == Affects::Set(set)
                || matches!(e.payload, Payload::RuleAmong(_, Some(other), _) if other == set)
        };
        check(
            !members.is_empty()
                && members.all(|slot| s.object(slot).zone() == Zone::Battlefield)
                && self.entries.iter().filter(named).count() == 1,
            "a rule change with a set of permanents that is empty, shared or off the battlefield",
            None,
        )
    }
}

impl<L: Layout> State<L> {
    /// Starts an effect of the card `source` that changes the rule the game numbered `rule` for
    /// `player` and leaves `among`, which may be none, alone: "only those creatures can attack this
    /// turn". A permanent that leaves is no longer one of them, and nothing that arrives later is
    /// (see CR 400.7).
    ///
    /// # Errors
    ///
    /// When the store or its table of sets is full.
    #[cold]
    #[inline(never)]
    pub fn start_rule_among(
        &mut self,
        source: L::Card,
        by: Option<Permanent<L>>,
        player: Seat,
        rule: RuleId,
        among: Permanents<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        debug_assert!(!duration.awaits_turn());
        let members = among.slots();
        debug_assert!(members.all(|slot| self.object(slot).zone() == Zone::Battlefield));
        let set = if members.is_empty() {
            None
        } else {
            Some(self.effects.sets.lock_in(members)?)
        };
        let payload = Payload::RuleAmong(rule, set, by);
        let timestamp = self.take_timestamp();
        let pushed = self.effects.entries.push(ContinuousEffect {
            source,
            timestamp,
            duration,
            affected: Affects::Player(player),
            payload,
        });
        if pushed.is_err() {
            if let Some(set) = set {
                self.effects.sets.release(set);
                self.effects.sets.trim();
            }
            return pushed;
        }
        self.effects.kinds.0 |= payload.kind();
        let rules = &mut self.effects.rules[player.index()];
        *rules = rules.with(rule);
        self.keyed |= members;
        Ok(())
    }

    /// The permanents that each effect started for `player` with a rule change of `rules` leaves
    /// alone ([`State::start_rule_among`]), one set for each such effect.
    #[cold]
    #[inline(never)]
    pub fn rules_among(
        &self,
        player: Seat,
        rules: Rules,
    ) -> impl Iterator<Item = Bitboard<L::Slot>> + '_ {
        self.pile_restrictions(player, rules)
            .map(|(members, _)| members)
    }

    /// Each permitted pile and the permanent that imposed it, if still on the battlefield.
    /// See CR 400.7: "An object that moves from one zone to another becomes a new object".
    pub fn pile_restrictions(
        &self,
        player: Seat,
        rules: Rules,
    ) -> impl Iterator<Item = (Bitboard<L::Slot>, Option<Permanent<L>>)> + '_ {
        (self.effects.of(Kinds::RULE_AMONG).iter()).filter_map(move |e| {
            let Payload::RuleAmong(rule, set, by) = e.payload else {
                return None;
            };
            (e.affected == Affects::Player(player) && rules.contains(rule)).then(|| {
                (
                    set.map_or(Bitboard::EMPTY, |set| self.effects.sets.members(set)),
                    by.filter(|p| self.permanent_at(p.slot()) == Some(*p)),
                )
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use vellum_card::Zone;

    use super::*;
    use crate::CardIx;
    use crate::ids::{CardId as _, SlotId as _};
    use crate::layout::{Large, Small};
    use crate::profile::Profile;
    use crate::relayout::Relayout as _;
    use crate::rule_changes::fixtures::{self, FLASH};
    use crate::store::Store as _;
    use crate::{LargeSlot, Slot};

    /// An empty pile changes the rule all the same, and one whose creatures have all left goes on as an
    /// empty one, in either layout. The end of the turn ends both and frees the places of their sets.
    #[test]
    fn a_rule_change_goes_on_without_the_permanents_it_leaves_alone() {
        let t = fixtures::table();
        let rule = t.rule_id(&FLASH).unwrap();
        let rules = Rules::NONE.with(rule);
        let mut s: State<Small> = State::new(&t, 7, Profile::EXACT).unwrap();
        let [first, second] = [3, 7].map(Slot::from_index);
        for slot in [first, second] {
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
        let start = |s: &mut State<Small>, among: Bitboard<Slot>| {
            let among = s.permanents_in(among);
            s.start_rule_among(
                CardIx::FIRST,
                None,
                Seat::P1,
                rule,
                among,
                Duration::EndOfTurn,
            )
            .unwrap();
        };
        start(&mut s, [first, second].into_iter().collect());
        // One in the pile is told apart from one that is not.
        assert_eq!(s.effects_on(first), s.effects_on(second));
        assert_ne!(s.effects_on(first), s.effects_on(Slot::from_index(9)));
        start(&mut s, Bitboard::EMPTY);
        let among = |s: &State<Small>| s.rules_among(Seat::P1, rules).collect::<Vec<_>>();
        assert_eq!(among(&s)[0].count(), 2);
        assert_eq!(among(&s)[1], Bitboard::EMPTY);
        assert_eq!(s.rules_among(Seat::P0, rules).count(), 0);
        assert!(s.started_rules_for(Seat::P1).contains(rule));
        assert_eq!(s.check_stores(&t), Ok(()));

        s.board().place(first, Zone::Graveyard).unwrap();
        s.board().place(first, Zone::Battlefield).unwrap();
        assert_eq!(among(&s)[0], Bitboard::single(second));
        let large: State<Large> = s.widen();
        let members: Vec<Bitboard<LargeSlot>> = large.rules_among(Seat::P1, rules).collect();
        assert_eq!(members[0], Bitboard::single(LargeSlot::from_index(7)));
        assert_eq!(large.relayout::<Small>(), s);

        s.board().place(second, Zone::Hand).unwrap();
        assert_eq!(among(&s), [Bitboard::EMPTY; 2]);
        assert_eq!(s.check_stores(&t), Ok(()));
        // The place that is free again is another effect's, and none of the first.
        start(&mut s, Bitboard::single(first));
        assert_eq!(among(&s)[0], Bitboard::EMPTY);
        assert_eq!(among(&s)[2], Bitboard::single(first));

        s.expire(Duration::EndOfTurn);
        assert_eq!(s.effects, Effects::empty());
        assert_eq!(s.check_stores(&t), Ok(()));
    }
}
