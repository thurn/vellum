//! What dealt damage this turn: "three or more sources you controlled dealt damage this turn",
//! "a creature that dealt damage this turn". And how much a source has dealt a player: "if it has
//! dealt 10 or more damage to that player this turn", one entry on the player who was dealt it
//! with the payload [`Payload::DamageToPlayer`], written only in a game with
//! [`crate::Capability::DamageToPlayersBySource`]. And how much a source has dealt in all, to
//! permanents too: "if it has dealt 3 or more damage this turn", one entry on the game with the
//! payload [`Payload::DamageBy`], written only in a game with
//! [`crate::Capability::DamageBySource`]. "A source you controlled dealt 5 or more damage this turn"
//! is the same payload on the player who controlled the source as it dealt the damage, written only
//! in a game with [`crate::Capability::DamageByControlledSource`].
//!
//! Each source is one entry on the player who controlled the source, with the payload
//! [`Payload::DamageSource`]. It names the source as it was when it dealt the damage, so it
//! outlives a source that leaves, and a permanent that returns is another source (see CR 400.7).
//! The entries end as the next turn begins and not in the cleanup step, where a source may still
//! deal damage. They are written only in a game with [`crate::Capability::RecordsDamageSources`].
//!
//! Implements: none. Records the sources of the damage that the rules deal.

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;
use crate::store::{Duration, Ended};
use crate::table::GameTable;

use super::{Affects, Continuous, Effects, Kinds, Payload};

impl<L: Layout> State<L> {
    /// Notes that `source` dealt damage this turn while `player` controlled it, and returns
    /// whether that was not noted yet: a source that deals damage twice is still one source.
    /// [`Full`] if the Effects store has no room for it.
    pub fn note_damage_source(&mut self, player: Seat, source: ObjectRef<L>) -> Result<bool, Full> {
        let noted = (self.effects.of(Kinds::DAMAGE_SOURCE).iter()).any(|e| {
            e.affected == Affects::Player(player) && e.payload == Payload::DamageSource(source)
        });
        if noted {
            return Ok(false);
        }
        self.start_effect(
            self.card(source.slot),
            Continuous::DamageSource(player, source),
            Duration::Indefinite,
        )?;
        Ok(true)
    }

    /// Whether `object` dealt damage this turn, whoever controlled it as it did
    /// ([`vellum_card::Filter::DealtDamageAsSourceThisTurn`]). With no source noted, one AND.
    #[inline]
    pub fn was_damage_source(&self, object: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::DamageSource(object))
    }

    /// Adds `amount` to the damage that `source` has dealt `player` this turn. `creatures`
    /// of the source's tokens dealt it as creatures: 1 for a creature that is no stack, and 0 for a
    /// source that is no creature. Returns how many of those had not dealt the player damage as
    /// creatures before: one that deals damage twice is still one creature. The tokens of a stack
    /// may deal damage one at a time, so each time counts others of them until all have. [`Full`]
    /// if the Effects store has no room for a first entry, or a number is past what `L` counts.
    pub fn note_damage_to_player(
        &mut self,
        source: ObjectRef<L>,
        player: Seat,
        amount: L::Count,
        creatures: L::Count,
    ) -> Result<L::Count, Full> {
        let tokens = if self.is_current(source) {
            self.multiplicity(source.slot).max(1)
        } else {
            1
        };
        let tokens = L::Count::try_from_u64(tokens).ok_or(Full::here())?;
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::DamageToPlayer(dealer, dealt, noted) = &mut e.payload
                && *dealer == source
                && e.affected == Affects::Player(player)
            {
                *dealt = dealt.checked_add(amount).ok_or(Full::here())?;
                // Fewer tokens may be left than were noted, if some were split off since.
                let known = *noted;
                *noted = (known.checked_add(creatures).ok_or(Full::here())?)
                    .min(tokens)
                    .max(known);
                return Ok(noted.saturating_sub(known));
            }
        }
        self.start_effect(
            self.card(source.slot),
            Continuous::DamageToPlayer(player, source, amount, creatures),
            Duration::Indefinite,
        )?;
        Ok(creatures)
    }

    /// How much damage `source` has dealt `player` this turn
    /// ([`vellum_card::Amount::DamageDealtByThisToPlayerThisTurn`],
    /// [`vellum_card::Filter::DealtDamageToYouThisTurn`]), also once it has left. With none
    /// noted, one AND.
    #[inline]
    pub fn damage_dealt_to(&self, source: ObjectRef<L>, player: Seat) -> L::Count {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .find_map(|e| {
                if let Payload::DamageToPlayer(dealer, dealt, _) = e.payload
                    && dealer == source
                    && e.affected == Affects::Player(player)
                {
                    Some(dealt)
                } else {
                    None
                }
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Adds `amount` to the damage that `source` has dealt this turn, whatever was dealt it.
    /// [`Full`] if the Effects store has no room for a first entry, or the sum is past what `L`
    /// counts.
    pub fn note_damage_by(&mut self, source: ObjectRef<L>, amount: L::Count) -> Result<(), Full> {
        self.add_damage_by(Continuous::DamageBy(source, amount), source, amount)
    }

    /// Adds `amount` to the damage that `source` has dealt this turn while `player` controlled it
    /// ([`vellum_card::Condition::OneSourceDealtAtLeast`]), whatever was dealt it. [`Full`] as
    /// [`State::note_damage_by`] says.
    pub fn note_controlled_damage(
        &mut self,
        player: Seat,
        source: ObjectRef<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let noted = Continuous::ControlledDamageBy(player, source, amount);
        self.add_damage_by(noted, source, amount)
    }

    /// Adds `amount` to the entry of `source` that affects what `noted` does, or starts `noted` if
    /// there is none.
    fn add_damage_by(
        &mut self,
        noted: Continuous<L>,
        source: ObjectRef<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let affected = noted.affected();
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::DamageBy(dealer, dealt) = &mut e.payload
                && *dealer == source
                && e.affected == affected
            {
                *dealt = dealt.checked_add(amount).ok_or(Full::here())?;
                return Ok(());
            }
        }
        self.start_effect(self.card(source.slot), noted, Duration::Indefinite)
    }

    /// Whether one source has dealt at least `n` damage this turn while `player` controlled it, also
    /// once it has left or another player controls it. With none noted, one AND.
    #[inline]
    pub fn one_source_dealt(&self, player: Seat, n: i64) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter()).any(|e| {
            e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::DamageBy(_, dealt) if dealt.to_i64() >= n)
        })
    }

    /// How much damage `source` has dealt this turn, to all recipients
    /// ([`vellum_card::Amount::DamageBySourceThisTurn`]), also once it has left. With none noted,
    /// one AND.
    #[inline]
    pub fn damage_dealt_by(&self, source: ObjectRef<L>) -> L::Count {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .find_map(|e| {
                if let Payload::DamageBy(dealer, dealt) = e.payload
                    && dealer == source
                    && e.affected == Affects::Game
                {
                    Some(dealt)
                } else {
                    None
                }
            })
            .unwrap_or(L::Count::ZERO)
    }
}

impl<L: Layout> Effects<L> {
    /// What the first note of this turn says, for a checkpoint that can't be taken while there is
    /// one: which source dealt damage, or which spell was cast.
    pub(super) fn turn_note_words(&self, t: &GameTable) -> Option<String> {
        const NOTES: u32 = Kinds::DAMAGE_SOURCE | Kinds::SPELL_CAST;
        let mut notes = self.of(NOTES).iter();
        let e = notes.find(|e| e.payload.kind() & NOTES != 0)?;
        let name = t.def(e.source).name;
        Some(if matches!(e.payload, Payload::SpellCast(..)) {
            format!("{name} cast this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::Enlisted(_))) {
            format!("a creature enlisted by {name} this combat")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::HadToAttack(_))) {
            format!("{name} had to attack this combat")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::Blocked(..))) {
            format!("{name} blocked this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::CouldAttack(_))) {
            format!("{name} could have attacked this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::TurnedUp(_))) {
            format!("{name} turned face up this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::GreatestExiled(..))) {
            format!("a card exiled this turn that {name} noted")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::Attacked(..))) {
            format!("a player attacked by {name} this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::Regenerated(..))) {
            format!("{name} regenerated this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::WasBlocked(_))) {
            format!("{name} was blocked this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::ActionTaken(..))) {
            format!("the action of {name} taken this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::GrantTriggered(..))) {
            format!("an ability granted by {name} triggered this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::Visited(_))) {
            format!("{name} visited this turn")
        } else if matches!(e.payload, Payload::TurnFact(TurnFact::CastMatching(..))) {
            format!("{name} cast this turn")
        } else {
            format!("damage dealt by {name} this turn")
        })
    }

    /// Ends the notes of which attackers enlisted a creature or had to attack, as the combat phase
    /// ends. They are on players and change no layer, so the state has nothing to settle.
    #[cold]
    #[inline(never)]
    pub(crate) fn forget_combat_facts(&mut self) {
        if self.kinds.0 & Kinds::DAMAGE_SOURCE != 0 {
            self.end(|e| {
                !matches!(
                    e.payload,
                    Payload::TurnFact(TurnFact::Enlisted(_) | TurnFact::HadToAttack(_))
                )
            });
        }
    }

    /// Ends the notes of what dealt damage and of which spells were cast ([`super::spell_names`]), as
    /// the next turn begins. With none, one AND. They change no layer, but a note on a permanent
    /// ([`TurnFact::Blocked`], [`TurnFact::EnteredWithAbility`]) may have been all that a store knew
    /// of it, so the caller settles what ended ([`State::settle_ended`]).
    #[inline]
    pub(crate) fn forget_turn_notes(&mut self) -> Ended {
        if self.kinds.0 & (Kinds::DAMAGE_SOURCE | Kinds::SPELL_CAST) != 0 {
            return self.end(|e| {
                // What marked the damage on a creature lasts as long as that damage does.
                if matches!(e.payload, Payload::TurnFact(TurnFact::MarkedBy(..))) {
                    return true;
                }
                !matches!(
                    e.payload,
                    Payload::DamageSource(_)
                        | Payload::DamageToPlayer(..)
                        | Payload::DamageBy(..)
                        | Payload::TurnFact(_)
                        | Payload::SpellCast(..)
                )
            });
        }
        Ended::default()
    }

    /// Notes of `to`, the tokens split off the stack `from`, what is noted of the stack: each
    /// token of a stack that dealt damage dealt it. No player's count of sources changes, since
    /// each token was counted as the stack dealt the damage.
    pub(crate) fn split_damage_source(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
    ) -> Result<(), Full> {
        if self.kinds.0 & Kinds::DAMAGE_SOURCE == 0 {
            return Ok(());
        }
        for i in 0..self.entries.len() {
            let mut entry = self.entries.as_slice()[i];
            if entry.payload == Payload::DamageSource(from) {
                entry.payload = Payload::DamageSource(to);
            } else if let Payload::DamageToPlayer(source, dealt, creatures) = entry.payload
                && source == from
            {
                // What is noted is what each token of the stack dealt.
                entry.payload = Payload::DamageToPlayer(to, dealt, creatures);
            } else if let Payload::DamageBy(source, dealt) = entry.payload
                && source == from
            {
                entry.payload = Payload::DamageBy(to, dealt);
            } else if entry.payload == Payload::TurnFact(TurnFact::Enlisted(from)) {
                entry.payload = Payload::TurnFact(TurnFact::Enlisted(to));
            } else if entry.payload == Payload::TurnFact(TurnFact::HadToAttack(from)) {
                entry.payload = Payload::TurnFact(TurnFact::HadToAttack(to));
            } else if let Payload::TurnFact(TurnFact::Blocked(attacker, player)) = entry.payload
                && attacker == from
            {
                entry.payload = Payload::TurnFact(TurnFact::Blocked(to, player));
            } else if entry.payload == Payload::TurnFact(TurnFact::CouldAttack(from)) {
                entry.payload = Payload::TurnFact(TurnFact::CouldAttack(to));
            } else if entry.payload == Payload::TurnFact(TurnFact::TurnedUp(from)) {
                entry.payload = Payload::TurnFact(TurnFact::TurnedUp(to));
            } else if let Payload::TurnFact(TurnFact::Regenerated(permanent, times)) = entry.payload
                && permanent == from
            {
                entry.payload = Payload::TurnFact(TurnFact::Regenerated(to, times));
            } else if entry.payload == Payload::TurnFact(TurnFact::WasBlocked(from)) {
                entry.payload = Payload::TurnFact(TurnFact::WasBlocked(to));
            } else if let Payload::TurnFact(TurnFact::MarkedBy(source, amount)) = entry.payload
                && source == from
            {
                entry.payload = Payload::TurnFact(TurnFact::MarkedBy(to, amount));
            } else if let Payload::TurnFact(TurnFact::PermanentDamagedBy(victim, number, amount)) =
                entry.payload
                && victim == from
            {
                entry.payload = Payload::TurnFact(TurnFact::PermanentDamagedBy(to, number, amount));
            } else if entry.payload == Payload::TurnFact(TurnFact::Damaged(from)) {
                entry.payload = Payload::TurnFact(TurnFact::Damaged(to));
            } else if let Payload::TurnFact(TurnFact::GrantTriggered(granter, card, ability)) =
                entry.payload
                && granter == from
            {
                entry.payload = Payload::TurnFact(TurnFact::GrantTriggered(to, card, ability));
            } else {
                continue;
            }
            self.entries.push(entry)?;
        }
        Ok(())
    }
}

/// A capability-gated turn fact stored in [`super::Effects`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurnFact<L: Layout> {
    /// `victim` was dealt this much damage this turn by sources the affected player controlled.
    DamageTakenFrom(ObjectRef<L>, L::Count),
    /// The affected permanent was put onto the battlefield this turn by this ability of `source`.
    EnteredWithAbility(ObjectRef<L>, L::Card, u8),
    /// This attacker, which the affected player controlled, enlisted a creature in the combat
    /// phase in progress. Unlike the other facts, it ends with that phase.
    Enlisted(ObjectRef<L>),
    /// This creature, which the affected player controlled, was declared as an attacker in the combat
    /// phase in progress while a requirement to attack applied to it
    /// ([`State::note_had_to_attack`]). It ends with that phase, as [`TurnFact::Enlisted`] does.
    HadToAttack(ObjectRef<L>),
    /// The affected creature blocked this attacker this turn, and this player controlled the attacker
    /// when it last did ([`State::note_blocked`]). It ends early if the affected creature leaves the
    /// battlefield, and outlives the attacker.
    Blocked(ObjectRef<L>, Seat),
    /// This creature, which the affected player controlled, could have been declared as an attacker
    /// this turn ([`State::note_could_attack`]).
    CouldAttack(ObjectRef<L>),
    /// This permanent, which the affected player controlled, turned face up this turn.
    TurnedUp(ObjectRef<L>),
    /// The greatest mana value, never 0, that this permanent, the affected one, has noted this turn
    /// ([`super::turn_facts`]).
    GreatestExiled(ObjectRef<L>, L::Count),
    /// The affected player declared this attacker attacking the player, as a creature of these
    /// kinds, never none: one bit for each filter a card asks about ([`super::turn_facts`]).
    Attacked(ObjectRef<L>, Seat, L::Count),
    /// This permanent, which the affected player controlled, regenerated this many times this turn
    /// ([`State::note_regenerated`]).
    Regenerated(ObjectRef<L>, L::Count),
    /// This creature, which the affected player controlled, became blocked this turn
    /// ([`State::note_became_blocked`]).
    WasBlocked(ObjectRef<L>),
    /// The affected permanent dealt this one damage this turn ([`State::note_damaged`]). It ends early
    /// if the affected permanent leaves the battlefield, and outlives the one it damaged.
    Damaged(ObjectRef<L>),
    /// This was the last spell that dealt the affected player damage this turn of those that the
    /// question with this number accepts ([`crate::memos::Met::SpellDamage`]), and this player
    /// controlled it then ([`State::note_spell_damage`]).
    SpellDamage(ObjectRef<L>, Seat, u8),
    /// This source dealt the affected creature this much, never 0, of the damage marked on it
    /// ([`State::note_marked_by`]). It ends as that damage is removed, not with the turn, and outlives
    /// the source.
    MarkedBy(ObjectRef<L>, L::Count),
    /// The affected player took the action of this ability of this source, which says "Do this only
    /// once each turn" ([`State::note_action_taken`]). It outlives the source.
    ActionTaken(ObjectRef<L>, L::Card, u8),
    /// The affected permanent's ability that this object grants it, one that triggers only so many
    /// times each turn, triggered this turn: one fact for each time
    /// ([`State::note_grant_triggered`]). It ends early if the affected permanent leaves the
    /// battlefield, and outlives the object that grants the ability.
    GrantTriggered(ObjectRef<L>, L::Card, u8),
    /// The affected player visited this Attraction this turn ([`State::note_visited`]). It outlives
    /// the Attraction.
    Visited(ObjectRef<L>),
    /// Sources that the game's question with this number accepts have dealt the affected player this
    /// much damage ([`vellum_card::Tally::DamageTakenFrom`]). The object is the first of them.
    PlayerDamagedBy(ObjectRef<L>, u8, L::Count),
    /// Sources other than this permanent that the game's question with this number accepts have dealt
    /// it this much damage ([`vellum_card::Amount::DamageTakenThisTurnFrom`]).
    PermanentDamagedBy(ObjectRef<L>, u8, L::Count),
    /// The affected player cast this spell, which the game's question with this number accepted as it
    /// was cast ([`vellum_card::ChoiceEffect::DealHalfOfSpellsDamage`]).
    CastMatching(ObjectRef<L>, u8),
}

impl<L: Layout> TurnFact<L> {
    /// The object this fact names beside what it affects.
    #[inline]
    pub(super) fn named(self) -> ObjectRef<L> {
        match self {
            TurnFact::DamageTakenFrom(object, _)
            | TurnFact::EnteredWithAbility(object, ..)
            | TurnFact::ActionTaken(object, ..)
            | TurnFact::GrantTriggered(object, ..)
            | TurnFact::Enlisted(object)
            | TurnFact::HadToAttack(object)
            | TurnFact::Blocked(object, _)
            | TurnFact::CouldAttack(object)
            | TurnFact::TurnedUp(object)
            | TurnFact::Visited(object)
            | TurnFact::GreatestExiled(object, _)
            | TurnFact::Attacked(object, ..)
            | TurnFact::Regenerated(object, _)
            | TurnFact::WasBlocked(object)
            | TurnFact::Damaged(object)
            | TurnFact::SpellDamage(object, ..)
            | TurnFact::PlayerDamagedBy(object, ..)
            | TurnFact::PermanentDamagedBy(object, ..)
            | TurnFact::CastMatching(object, _)
            | TurnFact::MarkedBy(object, _) => object,
        }
    }

    /// Moves the fact to layout `M`.
    pub(super) fn relayout<M: Layout>(self) -> TurnFact<M> {
        let object = |of: ObjectRef<L>| ObjectRef {
            slot: crate::relayout::slot(of.slot),
            incarnation: of.incarnation,
        };
        match self {
            TurnFact::DamageTakenFrom(victim, amount) => {
                TurnFact::DamageTakenFrom(object(victim), crate::relayout::number(amount))
            }
            TurnFact::EnteredWithAbility(source, c, ability) => {
                TurnFact::EnteredWithAbility(object(source), crate::relayout::card(c), ability)
            }
            TurnFact::ActionTaken(source, c, ability) => {
                TurnFact::ActionTaken(object(source), crate::relayout::card(c), ability)
            }
            TurnFact::GrantTriggered(granter, c, ability) => {
                TurnFact::GrantTriggered(object(granter), crate::relayout::card(c), ability)
            }
            TurnFact::Enlisted(attacker) => TurnFact::Enlisted(object(attacker)),
            TurnFact::HadToAttack(attacker) => TurnFact::HadToAttack(object(attacker)),
            TurnFact::Blocked(attacker, player) => TurnFact::Blocked(object(attacker), player),
            TurnFact::CouldAttack(creature) => TurnFact::CouldAttack(object(creature)),
            TurnFact::TurnedUp(permanent) => TurnFact::TurnedUp(object(permanent)),
            TurnFact::Visited(attraction) => TurnFact::Visited(object(attraction)),
            TurnFact::Regenerated(permanent, times) => {
                TurnFact::Regenerated(object(permanent), crate::relayout::number(times))
            }
            TurnFact::WasBlocked(attacker) => TurnFact::WasBlocked(object(attacker)),
            TurnFact::Damaged(victim) => TurnFact::Damaged(object(victim)),
            TurnFact::SpellDamage(spell, player, number) => {
                TurnFact::SpellDamage(object(spell), player, number)
            }
            TurnFact::PlayerDamagedBy(source, number, amount) => {
                TurnFact::PlayerDamagedBy(object(source), number, crate::relayout::number(amount))
            }
            TurnFact::PermanentDamagedBy(victim, number, amount) => TurnFact::PermanentDamagedBy(
                object(victim),
                number,
                crate::relayout::number(amount),
            ),
            TurnFact::CastMatching(spell, number) => TurnFact::CastMatching(object(spell), number),
            TurnFact::MarkedBy(source, amount) => {
                TurnFact::MarkedBy(object(source), crate::relayout::number(amount))
            }
            TurnFact::GreatestExiled(noter, value) => {
                TurnFact::GreatestExiled(object(noter), crate::relayout::number(value))
            }
            TurnFact::Attacked(attacker, defender, kinds) => {
                TurnFact::Attacked(object(attacker), defender, crate::relayout::number(kinds))
            }
        }
    }
}

impl<L: Layout> State<L> {
    /// Adds `amount`, more than 0, to the damage marked on the creature in `slot` that `source` dealt
    /// it ([`vellum_card::PermanentRule::LethalDamageFromOneSource`]). A source that left and came back
    /// is another object (see CR 400.7). Without `adds` it is the damage of another token of a stack
    /// than dealt the damage before, and only the most that one token dealt is kept.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room for a first entry, or the sum is past what `L`
    /// counts.
    #[cold]
    #[inline(never)]
    pub fn note_marked_by(
        &mut self,
        slot: L::Slot,
        source: ObjectRef<L>,
        amount: L::Count,
        adds: bool,
    ) -> Result<(), Full> {
        let ObjectRef { slot, incarnation } = self.object_ref(slot);
        let affected = Affects::Object { slot, incarnation };
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::TurnFact(TurnFact::MarkedBy(dealer, dealt)) = &mut e.payload
                && *dealer == source
                && e.affected == affected
            {
                *dealt = if adds {
                    dealt.checked_add(amount).ok_or(Full::here())?
                } else {
                    amount.max(*dealt)
                };
                return Ok(());
            }
        }
        self.start_effect(
            self.card(source.slot),
            Continuous::TurnFact(affected, TurnFact::MarkedBy(source, amount)),
            Duration::Indefinite,
        )
    }

    /// The most of the damage marked on the creature in `slot` that a single source dealt it.
    pub fn most_marked_by_one(&self, slot: L::Slot) -> L::Count {
        (self.effects.of(Kinds::MARKED_BY).iter())
            .filter(|e| e.affected.as_object().is_some_and(|on| on.slot == slot))
            .filter_map(|e| {
                if let Payload::TurnFact(TurnFact::MarkedBy(_, dealt)) = e.payload {
                    Some(dealt)
                } else {
                    None
                }
            })
            .max()
            .unwrap_or(L::Count::ZERO)
    }

    /// Forgets what dealt the damage marked on the permanents that `healed` accepts, as that damage is
    /// removed. With no such note, one AND.
    #[inline]
    pub(crate) fn forget_marked_by(&mut self, healed: &dyn Fn(L::Slot) -> bool) {
        if self.effects.kinds.0 & Kinds::MARKED_BY != 0 {
            let done = self.effects.end(|e| {
                !matches!(e.payload, Payload::TurnFact(TurnFact::MarkedBy(..)))
                    || !e.affected.as_object().is_some_and(|on| healed(on.slot))
            });
            self.settle_ended(done);
        }
    }

    /// Adds `amount` to the damage that `victim` was dealt this turn by sources `by` controlled
    /// at damage time ([`vellum_card::Amount::DamageTakenFromThisTurn`]). Outlives `victim`
    /// leaving the battlefield and ends as the next turn begins.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room for a first entry, or the sum is past what `L`
    /// counts.
    pub fn note_damage_taken_from(
        &mut self,
        victim: ObjectRef<L>,
        by: Seat,
        amount: L::Count,
    ) -> Result<(), Full> {
        if self.effects.kinds.0 & Kinds::DAMAGE_SOURCE != 0 {
            for e in self.effects.entries.as_mut_slice() {
                if let Payload::TurnFact(TurnFact::DamageTakenFrom(damaged, dealt)) = &mut e.payload
                    && *damaged == victim
                    && e.affected == Affects::Player(by)
                {
                    *dealt = dealt.checked_add(amount).ok_or(Full::here())?;
                    return Ok(());
                }
            }
        }
        self.start_effect(
            self.card(victim.slot),
            Continuous::TurnFact(
                Affects::Player(by),
                TurnFact::DamageTakenFrom(victim, amount),
            ),
            Duration::Indefinite,
        )
    }

    /// How much damage `victim` was dealt this turn by sources `by` controlled at damage time
    /// ([`vellum_card::Amount::DamageTakenFromThisTurn`]), also once `victim` has left.
    #[inline]
    pub fn damage_taken_from(&self, victim: ObjectRef<L>, by: Seat) -> L::Count {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .find_map(|e| {
                if let Payload::TurnFact(TurnFact::DamageTakenFrom(damaged, dealt)) = e.payload
                    && damaged == victim
                    && e.affected == Affects::Player(by)
                {
                    Some(dealt)
                } else {
                    None
                }
            })
            .unwrap_or(L::Count::ZERO)
    }

    /// Notes that `entered` was put onto the battlefield by this particular ability of `source`
    /// ([`vellum_card::Condition::EnteredWithThisAbility`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    pub fn note_entered_with_ability(
        &mut self,
        entered: ObjectRef<L>,
        source: ObjectRef<L>,
        card: L::Card,
        ability: u8,
    ) -> Result<(), Full> {
        self.start_effect(
            card,
            Continuous::TurnFact(
                Affects::Object {
                    slot: entered.slot,
                    incarnation: entered.incarnation,
                },
                TurnFact::EnteredWithAbility(source, card, ability),
            ),
            Duration::Indefinite,
        )
    }

    /// Whether `entered` was put onto the battlefield by this particular ability of `source`
    /// ([`vellum_card::Condition::EnteredWithThisAbility`]).
    #[inline]
    pub fn entered_with_ability(
        &self,
        entered: ObjectRef<L>,
        source: ObjectRef<L>,
        card: L::Card,
        ability: u8,
    ) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter()).any(|e| {
            e.affected
                == Affects::Object {
                    slot: entered.slot,
                    incarnation: entered.incarnation,
                }
                && e.payload
                    == Payload::TurnFact(TurnFact::EnteredWithAbility(source, card, ability))
        })
    }

    /// Notes that `attacker` enlisted a creature in the combat phase in progress
    /// ([`vellum_card::Filter::EnlistedThisCombat`]). An attacker with two enlist abilities may
    /// enlist twice, and is noted once.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_enlisted(&mut self, attacker: ObjectRef<L>) -> Result<(), Full> {
        if self.enlisted_this_combat(attacker) {
            return Ok(());
        }
        self.start_effect(
            self.card(attacker.slot),
            Continuous::TurnFact(
                Affects::Player(self.controller(attacker.slot)),
                TurnFact::Enlisted(attacker),
            ),
            Duration::Indefinite,
        )
    }

    /// Whether `attacker` enlisted a creature in the combat phase in progress
    /// ([`vellum_card::Filter::EnlistedThisCombat`]), also once either has left the battlefield.
    #[inline]
    pub fn enlisted_this_combat(&self, attacker: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::TurnFact(TurnFact::Enlisted(attacker)))
    }

    /// Notes that `permanent` turned face up this turn
    /// ([`vellum_card::Filter::TurnedUpThisTurn`]). One turned face up twice is noted once.
    ///
    /// # Errors
    ///
    /// [`Full`] if the Effects store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_turned_up(&mut self, permanent: ObjectRef<L>) -> Result<(), Full> {
        if self.turned_up_this_turn(permanent) {
            return Ok(());
        }
        self.start_effect(
            self.card(permanent.slot),
            Continuous::TurnFact(
                Affects::Player(self.controller(permanent.slot)),
                TurnFact::TurnedUp(permanent),
            ),
            Duration::Indefinite,
        )
    }

    /// Whether `permanent` turned face up this turn ([`vellum_card::Filter::TurnedUpThisTurn`]),
    /// also once it has left the battlefield. With no fact of the turn noted, one AND.
    #[inline]
    pub fn turned_up_this_turn(&self, permanent: ObjectRef<L>) -> bool {
        (self.effects.of(Kinds::DAMAGE_SOURCE).iter())
            .any(|e| e.payload == Payload::TurnFact(TurnFact::TurnedUp(permanent)))
    }
}
