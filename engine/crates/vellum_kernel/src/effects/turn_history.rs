//! What happened to permanents and players this turn that an effect asks about later in it: how often a
//! permanent regenerated ([`vellum_card::Amount::TimesRegeneratedThisTurn`]), which creatures became
//! blocked ([`vellum_card::Filter::WasBlockedThisTurn`]), which permanents dealt another damage
//! ([`vellum_card::Filter::DealtDamageToThisThisTurn`]), which abilities that say "Do this only once
//! each turn" had their action taken ([`vellum_card::Limit::DoOnceEachTurn`]), and who controlled the last spell of a kind
//! that dealt a player damage ([`vellum_card::PlayerDamage`]).
//!
//! Each is a [`TurnFact`], which ends as the next turn begins and is written only in a game with a card
//! that asks. It names an object as it was then, so it answers for one that has left (see CR 608.2h).
//!
//! Implements: none. The rules note each fact as it happens.

use vellum_card::Filter;

use crate::bitboard::Bitboard;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::memos::Met;
use crate::object::ObjectRef;
use crate::reference::Permanent;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::store::Duration;
use crate::table::GameTable;

use super::damage_sources::TurnFact;
use super::{Affects, Continuous, Kinds, Payload, Subject};

impl<L: Layout> State<L> {
    /// Starts the entry of `fact` about `affected`, which lasts until the next turn begins.
    fn note_turn_fact(
        &mut self,
        card: L::Card,
        affected: Affects<L>,
        fact: TurnFact<L>,
    ) -> Result<(), Full> {
        let noted = Continuous::TurnFact(affected, fact);
        self.start_effect(card, noted, Duration::Indefinite)
    }

    /// Notes that `permanent` regenerated once more this turn.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room for a first entry, or the number is past what `L`
    /// counts.
    #[cold]
    #[inline(never)]
    pub fn note_regenerated(&mut self, permanent: ObjectRef<L>) -> Result<(), Full> {
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::TurnFact(TurnFact::Regenerated(noted, times)) = &mut e.payload
                && *noted == permanent
            {
                *times = times.checked_add(L::Count::ONE).ok_or(Full::here())?;
                return Ok(());
            }
        }
        self.note_turn_fact(
            self.card(permanent.slot),
            Affects::Player(self.controller(permanent.slot)),
            TurnFact::Regenerated(permanent, L::Count::ONE),
        )
    }

    /// How many times `permanent` regenerated this turn, also once it has left.
    pub fn times_regenerated(&self, permanent: ObjectRef<L>) -> L::Count {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .find_map(|e| {
                if let Payload::TurnFact(TurnFact::Regenerated(noted, times)) = e.payload
                    && noted == permanent
                {
                    Some(times)
                } else {
                    None
                }
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Notes each attacking creature that is a blocked creature now as one that became blocked this
    /// turn. Called as blocks are declared and whenever an effect makes a creature blocked.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_became_blocked(&mut self) -> Result<(), Full> {
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            let attacker = self.object_ref(slot);
            if self.object(slot).is_blocked() && !self.was_blocked_this_turn(attacker) {
                self.note_turn_fact(
                    self.card(slot),
                    Affects::Player(self.controller(slot)),
                    TurnFact::WasBlocked(attacker),
                )?;
            }
        }
        Ok(())
    }

    /// Whether `creature` became blocked this turn, also once it has left.
    pub fn was_blocked_this_turn(&self, creature: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::TurnFact(TurnFact::WasBlocked(creature)))
    }

    /// Notes that the permanent `dealer` dealt `victim` damage. Noting it again does nothing more.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_damaged(&mut self, dealer: ObjectRef<L>, victim: ObjectRef<L>) -> Result<(), Full> {
        if self.damagers_of(victim).contains(dealer.slot) {
            return Ok(());
        }
        let affected = Affects::Object {
            slot: dealer.slot,
            incarnation: dealer.incarnation,
        };
        self.note_turn_fact(self.card(dealer.slot), affected, TurnFact::Damaged(victim))
    }

    /// The permanents that dealt `victim` damage this turn and are still the same objects, also once
    /// `victim` has left.
    pub fn damagers_of(&self, victim: ObjectRef<L>) -> Bitboard<L::Slot> {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .filter(|e| e.payload == Payload::TurnFact(TurnFact::Damaged(victim)))
            .filter_map(|e| e.affected.as_object())
            .map(|dealer| dealer.slot)
            .collect()
    }

    /// Has `victim`, a creature that `dealer` dealt damage, be unable to regenerate for the rest of the
    /// turn if an effect in force says so of what `dealer` deals damage to
    /// ([`vellum_card::RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE`]). The effect keeps the dealer as
    /// the object it was, so it goes on once that has left.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn ban_regeneration_after_damage(
        &mut self,
        t: &GameTable,
        victim: Permanent<L>,
        dealer: ObjectRef<L>,
    ) -> Result<(), Full> {
        let bans = t.rules_of(RuleKind::CantBeRegenerated);
        let ban = (self.effects.of(Kinds::RULE).iter()).find_map(|e| {
            if let Payload::RuleWith(rule, of) = e.payload
                && of == dealer
                && bans.contains(rule)
            {
                Some((e.source, rule, e.duration))
            } else {
                None
            }
        });
        let Some((source, rule, duration)) = ban else {
            return Ok(());
        };
        if !self.effect_rules_on(victim.into()).common(bans).is_empty() {
            return Ok(());
        }
        let banned = Continuous::Rule(Subject::Object(victim.into()), rule);
        self.start_effect(source, banned, duration)
    }

    /// Notes that `spell`, which `controller` controls, dealt `player` damage, in place of the last
    /// spell that did, for each question of the game that `accepts` answers yes
    /// ([`Met::SpellDamage`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_spell_damage(
        &mut self,
        t: &GameTable,
        player: Seat,
        spell: ObjectRef<L>,
        controller: Seat,
        accepts: &dyn Fn(&State<L>, &'static Filter) -> bool,
    ) -> Result<(), Full> {
        for (number, &met) in t.tallies().met().iter().enumerate() {
            let Met::SpellDamage(spells) = met else {
                continue;
            };
            if !accepts(self, spells) {
                continue;
            }
            let number = u8::try_from(number).map_err(|_| Full::here())?;
            let fact = TurnFact::SpellDamage(spell, controller, number);
            let noted = self.effects.entries.as_mut_slice().iter_mut().find(|e| {
                e.affected == Affects::Player(player)
                    && matches!(e.payload,
                        Payload::TurnFact(TurnFact::SpellDamage(.., asked)) if asked == number)
            });
            if let Some(noted) = noted {
                noted.payload = Payload::TurnFact(fact);
            } else {
                self.note_turn_fact(self.card(spell.slot), Affects::Player(player), fact)?;
            }
        }
        Ok(())
    }

    /// Who controlled the last spell that `spells` accepts, one of the game's questions, of those that
    /// dealt `player` damage this turn, as it dealt the damage. None if none did.
    pub fn last_spell_to_damage(
        &self,
        t: &GameTable,
        player: Seat,
        spells: &'static Filter,
    ) -> Option<Seat> {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter()).find_map(|e| {
            if let Payload::TurnFact(TurnFact::SpellDamage(_, controller, number)) = e.payload
                && e.affected == Affects::Player(player)
                && t.tallies().met().get(usize::from(number)) == Some(&Met::SpellDamage(spells))
            {
                Some(controller)
            } else {
                None
            }
        })
    }

    /// Adds `amount`, the damage that a source just dealt `player` or the permanent `victim`, for each
    /// question of the game that `accepts` answers yes ([`Met::DamageFrom`]). `source` is that source.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room, or a sum is past what `L` counts.
    #[cold]
    #[inline(never)]
    pub fn add_damage_from(
        &mut self,
        t: &GameTable,
        source: ObjectRef<L>,
        victim: Subject<L>,
        amount: L::Count,
        accepts: &dyn Fn(&State<L>, &'static Filter) -> bool,
    ) -> Result<(), Full> {
        for (number, &met) in t.tallies().met().iter().enumerate() {
            let Met::DamageFrom(sources) = met else {
                continue;
            };
            if !accepts(self, sources) {
                continue;
            }
            let number = u8::try_from(number).map_err(|_| Full::here())?;
            let mut noted = false;
            for e in self.effects.entries.as_mut_slice() {
                let affected = e.affected;
                let Payload::TurnFact(fact) = &mut e.payload else {
                    continue;
                };
                let dealt = match (victim, fact) {
                    (Subject::Player(player), TurnFact::PlayerDamagedBy(_, asked, dealt))
                        if *asked == number && affected == Affects::Player(player) =>
                    {
                        dealt
                    }
                    (
                        Subject::Object(object),
                        TurnFact::PermanentDamagedBy(damaged, asked, dealt),
                    ) if *asked == number && *damaged == object => dealt,
                    _ => continue,
                };
                *dealt = dealt.checked_add(amount).ok_or(Full::here())?;
                noted = true;
                break;
            }
            if noted {
                continue;
            }
            let (affected, fact) = match victim {
                Subject::Player(player) => (
                    Affects::Player(player),
                    TurnFact::PlayerDamagedBy(source, number, amount),
                ),
                Subject::Object(object) => (
                    Affects::Game,
                    TurnFact::PermanentDamagedBy(object, number, amount),
                ),
            };
            self.note_turn_fact(self.card(source.slot), affected, fact)?;
        }
        Ok(())
    }

    /// How much damage the sources that `sources` accepts, one of the game's questions, have dealt
    /// `victim` this turn, a player or a permanent also once it has left. A permanent's own damage to
    /// itself is no part of it. With none noted, one AND.
    pub fn damage_from(
        &self,
        t: &GameTable,
        victim: Subject<L>,
        sources: &'static Filter,
    ) -> L::Count {
        let asks = |number: u8| {
            t.tallies().met().get(usize::from(number)) == Some(&Met::DamageFrom(sources))
        };
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .find_map(|e| match (victim, e.payload) {
                (
                    Subject::Player(player),
                    Payload::TurnFact(TurnFact::PlayerDamagedBy(_, number, dealt)),
                ) if e.affected == Affects::Player(player) && asks(number) => Some(dealt),
                (
                    Subject::Object(object),
                    Payload::TurnFact(TurnFact::PermanentDamagedBy(damaged, number, dealt)),
                ) if damaged == object && asks(number) => Some(dealt),
                _ => None,
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Notes that `player` has just cast the spell in `slot`, for each question of the game that
    /// accepts it as it is now ([`Met::CastAs`]). The note outlives the spell, whatever becomes of it,
    /// and names it as the object its damage is added up under ([`State::damage_dealt_by`]). The
    /// layers are up to date.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_cast_as(&mut self, t: &GameTable, player: Seat, slot: L::Slot) -> Result<(), Full> {
        for (number, &met) in t.tallies().met().iter().enumerate() {
            if let Met::CastAs(spells) = met
                && spells.matches(self, t, slot, player, &vellum_card::Words::NONE)
            {
                let number = u8::try_from(number).map_err(|_| Full::here())?;
                let fact = TurnFact::CastMatching(self.object_ref(slot), number);
                self.note_turn_fact(self.card(slot), Affects::Player(player), fact)?;
            }
        }
        Ok(())
    }

    /// The spells cast this turn that `spells` accepts, one of the game's questions, in the order they
    /// were cast: who cast each, the object it was on the stack, and its card.
    pub fn spells_cast_as(
        &self,
        t: &GameTable,
        spells: &'static Filter,
    ) -> Vec<(Seat, ObjectRef<L>, L::Card)> {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .filter_map(|e| match (e.affected, e.payload) {
                (
                    Affects::Player(caster),
                    Payload::TurnFact(TurnFact::CastMatching(spell, number)),
                ) if t.tallies().met().get(usize::from(number)) == Some(&Met::CastAs(spells)) => {
                    Some((caster, spell, e.source))
                }
                _ => None,
            })
            .collect()
    }

    /// Notes that `player` visited `attraction` this turn, and returns whether that was not noted yet:
    /// an Attraction visited twice is still one that they visited. The note outlives the Attraction,
    /// and one that leaves and comes back is another object (see CR 400.7).
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_visited(&mut self, player: Seat, attraction: ObjectRef<L>) -> Result<bool, Full> {
        let fact = TurnFact::Visited(attraction);
        let by = Affects::Player(player);
        if (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.affected == by && e.payload == Payload::TurnFact(fact))
        {
            return Ok(false);
        }
        self.note_turn_fact(self.card(attraction.slot), by, fact)?;
        Ok(true)
    }

    /// Notes that `player` took the action of `ability` of `card`, which says "Do this only once each
    /// turn", for the object `source` that had it. The permanent's own memo of the use ends as it
    /// leaves the battlefield. This does not, so another trigger of the same object and player that
    /// is still waiting to resolve finds that the action was taken.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    pub fn note_action_taken(
        &mut self,
        player: Seat,
        source: ObjectRef<L>,
        card: L::Card,
        ability: u8,
    ) -> Result<(), Full> {
        if self.action_taken(player, source, card, ability) {
            return Ok(());
        }
        let fact = TurnFact::ActionTaken(source, card, ability);
        self.note_turn_fact(card, Affects::Player(player), fact)
    }

    /// Whether `player` was noted as having taken the action of `ability` of `card` this turn for
    /// the object `source` ([`State::note_action_taken`]).
    pub fn action_taken(
        &self,
        player: Seat,
        source: ObjectRef<L>,
        card: L::Card,
        ability: u8,
    ) -> bool {
        let by = Affects::Player(player);
        let taken = Payload::TurnFact(TurnFact::ActionTaken(source, card, ability));
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.affected == by && e.payload == taken)
    }

    /// Notes that the ability `ability` of `card` that `granter` grants the permanent in `slot`, one
    /// that triggers only so many times each turn, triggered once more. An ability that another
    /// object grants is another ability, and an object that left and came back is another object (see
    /// CR 400.7), so the note names the object that grants it.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_grant_triggered(
        &mut self,
        slot: L::Slot,
        granter: ObjectRef<L>,
        card: L::Card,
        ability: u8,
    ) -> Result<(), Full> {
        let ObjectRef { slot, incarnation } = self.object_ref(slot);
        let affected = Affects::Object { slot, incarnation };
        let fact = TurnFact::GrantTriggered(granter, card, ability);
        self.note_turn_fact(card, affected, fact)
    }

    /// How many times this turn the ability that `granter` grants the permanent in `slot` has
    /// triggered ([`State::note_grant_triggered`]).
    pub fn grant_triggered_this_turn(
        &self,
        slot: L::Slot,
        granter: ObjectRef<L>,
        card: L::Card,
        ability: u8,
    ) -> u64 {
        let fact = Payload::TurnFact(TurnFact::GrantTriggered(granter, card, ability));
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .filter(|e| {
                e.payload == fact && e.affected.as_object().is_some_and(|of| of.slot == slot)
            })
            .fold(0, |n, _| n + 1)
    }
}
