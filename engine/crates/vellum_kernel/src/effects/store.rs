//! What the Effects store implements once, whatever its entries are (the crate's contract,
//! "Stores"): the empty store, what ends its entries, whether it fits a layout and how it
//! converts to one, its invariants, and what a checkpoint would lose of it.
//!
//! Implements: none. Maintains effect indexes and converts the store between layouts.

use crate::bitboard::Bitboard;
use crate::fit::{Misfit, fits_number, room};
use crate::fixed::Full;
use crate::ids::{CardId, Seat, SlotId};
use crate::invariants::{At, Violation, check};
use crate::last_known::ChangedNames as _;
use crate::layout::{Layout, Number, Queue, Table};
use crate::memos::LinkKind;
use crate::object::ObjectRef;
use crate::relayout::{Relayout, card, per_player, queue, slot};
use crate::rule_changes::Rules;
use crate::stack::AS_PRINTED;
use crate::state::{State, Zone};
use crate::store::{Duration, Ended, SeatBoundKind, Store};
use crate::table::GameTable;

use super::sets::Sets;
use super::{
    Affects, Continuous, ContinuousEffect, EFFECTS, Effects, Kinds, LayerChange, Payload,
    RegenerationRider,
};

impl<L: Layout> Store<L> for Effects<L> {
    fn empty() -> Self {
        Effects {
            entries: Default::default(),
            sets: Sets::empty(),
            kinds: Kinds::default(),
            rules: Table::filled(Rules::NONE),
        }
    }

    fn keys(&self) -> Bitboard<L::Slot> {
        let objects: Bitboard<L::Slot> = (self.entries.iter())
            .filter_map(|e| e.affected.as_object())
            .map(|r| r.slot)
            .collect();
        objects | self.sets.all()
    }

    /// Sources chosen for prevention shields and redirections of damage, the object that a shield
    /// about the others leaves out ([`super::ShieldFilter::OtherPermanents`]), the objects a rule
    /// change for another is about ([`Payload::RuleWith`]), the source of what a
    /// regeneration shield does as it is used, and the sources of this turn's damage
    /// ([`Payload::DamageSource`], [`Payload::DamageToPlayer`], [`Payload::DamageBy`]). Such an
    /// entry distinguishes the object it names from an otherwise interchangeable object, even when
    /// both have the same characteristics.
    #[inline]
    fn names(&self) -> Bitboard<L::Slot> {
        const NAMING: u32 = Kinds::PREVENTION
            | Kinds::DAMAGE
            | Kinds::EXTRA_TURN
            | Kinds::REGENERATION
            | Kinds::RULE
            | Kinds::DAMAGE_SOURCE
            | Kinds::STICKER
            | Kinds::COPIED_INHERITED;
        let mut named = Bitboard::EMPTY;
        for entry in self.of(NAMING) {
            let one = if let Payload::ExtraTurn(Some(of), _)
            | Payload::Regeneration(Some(RegenerationRider { of, .. })) = entry.payload
            {
                of.source
            } else if let Payload::RuleWith(_, other) = entry.payload {
                Some(other)
            } else if let Payload::DamageSource(source)
            | Payload::DamageToPlayer(source, ..)
            | Payload::DamageBy(source, _) = entry.payload
            {
                Some(source)
            } else if let Payload::StickerHeir(holder) = entry.payload {
                Some(holder)
            } else if let Payload::CopiedInherited(_, Some(creator)) = entry.payload {
                named.insert(creator.slot);
                None
            } else if let Payload::TurnFact(fact) = entry.payload {
                Some(fact.named())
            } else if let Payload::Damage(damage) = entry.payload {
                if let Some(protected) = damage.protected() {
                    named.insert(protected.slot);
                }
                damage.from()
            } else if let Payload::Prevent(_) = entry.payload {
                for object in entry.objects_of_shield().into_iter().flatten() {
                    named.insert(object.slot);
                }
                entry.left_out_by_shield()
            } else {
                None
            };
            if let Some(object) = one {
                named.insert(object.slot);
            }
        }
        named
    }

    fn forget(&mut self, slot: L::Slot) -> Ended {
        // The object is a member of no set from here
        // (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007): what the slot holds
        // next is "a new object with no memory of, or relation to, its previous existence").
        // An effect whose set it was the last of ends below; one with other members goes on.
        let left = self.sets.leave(slot);
        // Every entry about a slot is about its current object (the store's invariant), so
        // the slot names what ended.
        // An entry about the slot's object for another ends with either. One for a player that
        // leaves the object out goes on for the rest.
        let mut done = self.end(|e| {
            e.affected.as_object().is_none_or(|r| {
                r.slot != slot
                    && !matches!(e.payload, Payload::RuleWith(_, other) if other.slot == slot)
            })
        });
        // A set's effect is a layer change, which the object that left no longer has.
        done.any |= left;
        done.layer_input |= left;
        done
    }

    #[inline]
    fn expire(&mut self, ended: Duration) -> Ended {
        if self.entries.is_empty() {
            return Ended::default();
        }
        self.end(|e| e.duration != ended)
    }

    fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        room(
            "the continuous effects",
            self.entries.len(),
            <M::Queue<ContinuousEffect<M>, EFFECTS> as Queue<_>>::CAPACITY,
        )?;
        for e in self.entries.iter() {
            match e.payload {
                Payload::Copy(values)
                | Payload::EntryChoice(values)
                | Payload::RulesText(values)
                | Payload::SpellResolved(values) => values.fits::<M>()?,
                Payload::SpellCast(values, names) => {
                    values.fits::<M>()?;
                    M::ChangedNames::keep(names.names()).map_err(|_| Misfit::DepartedNames)?;
                }
                Payload::Layer(change) => change.fits::<M>()?,
                Payload::EntersWith(_, count) => {
                    fits_number::<M::Count>("additional counters", count.to_i64())?;
                }
                Payload::CopiedInherited(x, _) => {
                    fits_number::<M::Count>("copied X", x.to_i64())?;
                }
                Payload::ReplacingAbout(.., x) => {
                    fits_number::<M::Count>("the X of a permanent", x.to_i64())?;
                }
                Payload::DamageToPlayer(_, amount, creatures) => {
                    fits_number::<M::Count>("creatures that dealt damage", creatures.to_i64())?;
                    fits_number::<M::Count>("damage dealt to a player", amount.to_i64())?;
                }
                Payload::DamageBy(_, amount)
                | Payload::TurnFact(
                    super::damage_sources::TurnFact::DamageTakenFrom(_, amount)
                    | super::damage_sources::TurnFact::MarkedBy(_, amount, _)
                    | super::damage_sources::TurnFact::PlayerDamagedBy(.., amount)
                    | super::damage_sources::TurnFact::PermanentDamagedBy(.., amount),
                ) => {
                    fits_number::<M::Count>("damage dealt this turn", amount.to_i64())?;
                }
                Payload::TurnFact(
                    super::damage_sources::TurnFact::GreatestExiled(_, number)
                    | super::damage_sources::TurnFact::Attacked(.., number),
                ) => fits_number::<M::Count>("what is noted this turn", number.to_i64())?,
                Payload::TurnFact(super::damage_sources::TurnFact::Regenerated(_, times)) => {
                    fits_number::<M::Count>("times regenerated this turn", times.to_i64())?;
                }
                Payload::Prevent(super::Shield {
                    limit: super::ShieldLimit::Next(left),
                    ..
                }) => fits_number::<M::Count>("what is left of a shield", left.to_i64())?,
                Payload::Cast(terms) | Payload::CastExiledWith(terms) => terms.fits::<M>()?,
                Payload::Move(_)
                | Payload::Rule(_)
                | Payload::RuleBy(..)
                | Payload::RuleWith(..)
                | Payload::RuleAmong(..)
                | Payload::Cost(_)
                | Payload::Regeneration(_)
                | Payload::Prevent(_)
                | Payload::Text(_)
                | Payload::RuleWords(..)
                | Payload::Control(..)
                | Payload::ExtraTurn(..)
                | Payload::InPhase(..)
                | Payload::Damage(_)
                | Payload::EntersWithBy(_)
                | Payload::Replacing(_)
                | Payload::ReplacingFor(..)
                | Payload::NextDraw(_)
                | Payload::NextLoss(_)
                | Payload::OneTime(_)
                | Payload::DamageSource(_)
                | Payload::CardAbility(_)
                | Payload::CardBarred
                | Payload::CardJumpStart
                | Payload::CardEscape(_)
                | Payload::Sheet { .. }
                | Payload::Sticker { .. }
                | Payload::StickerHeir(_)
                | Payload::KnownSticker { .. }
                | Payload::Lingering(_)
                | Payload::CastOncePerType(..)
                | Payload::TurnFact(
                    super::damage_sources::TurnFact::EnteredWithAbility(..)
                    | super::damage_sources::TurnFact::ActionTaken(..)
                    | super::damage_sources::TurnFact::GrantTriggered(..)
                    | super::damage_sources::TurnFact::Enlisted(_)
                    | super::damage_sources::TurnFact::HadToAttack(_)
                    | super::damage_sources::TurnFact::Blocked(..)
                    | super::damage_sources::TurnFact::CouldAttack(_)
                    | super::damage_sources::TurnFact::TurnedUp(_)
                    | super::damage_sources::TurnFact::Visited(_)
                    | super::damage_sources::TurnFact::WasBlocked(_)
                    | super::damage_sources::TurnFact::Damaged(_)
                    | super::damage_sources::TurnFact::SpellDamage(..)
                    | super::damage_sources::TurnFact::CastMatching(..),
                )
                | Payload::Mana(_) => {}
            }
        }
        self.sets.fits::<M>()
    }

    fn check(&self, s: &State<L>, t: &GameTable) -> Result<(), Violation> {
        let mut kinds = 0;
        let mut rules: L::PerPlayer<Rules> = Table::filled(Rules::NONE);
        for e in self.entries.iter() {
            kinds |= e.payload.kind();
            if let Some((player, rule)) = e.player_rule() {
                rules[player.index()] = rules[player.index()].with(rule);
            }
            let at = match e.affected {
                Affects::Object { slot, incarnation } => {
                    let at = Some(At::Slot(slot.index()));
                    check(
                        s.is_current(ObjectRef { slot, incarnation }),
                        "an effect on an object that has ended",
                        at,
                    )?;
                    at
                }
                Affects::Player(player) => {
                    check(
                        is_player_payload(e.payload),
                        "an effect on a player of a kind that only an object or the game has",
                        Some(At::Player(player)),
                    )?;
                    None
                }
                Affects::Set(set) => {
                    let members = self.sets.members(set);
                    check(
                        !members.is_empty(),
                        "an effect on a set with no member left",
                        None,
                    )?;
                    check(
                        matches!(e.payload, Payload::Layer(_)),
                        "an effect on a set that is no layer change",
                        None,
                    )?;
                    // An object that left the battlefield left the set as it did.
                    let elsewhere = members
                        .iter()
                        .find(|&slot| s.object(slot).zone() != Zone::Battlefield);
                    check(
                        elsewhere.is_none(),
                        "a locked-in set with a member off the battlefield",
                        elsewhere.map(|slot| At::Slot(slot.index())),
                    )?;
                    None
                }
                Affects::Game => {
                    check(
                        e.payload.is_of_the_game(),
                        "a game-wide effect that is no change to mana or text, or note of damage",
                        None,
                    )?;
                    None
                }
            };
            if let Payload::RuleAmong(_, Some(set), _) = e.payload {
                self.check_set_of_rule(s, set)?;
            }
            check(e.source.index() < t.len(), "an effect of no card", at)?;
        }
        self.check_sets()?;
        check(
            kinds == self.kinds.0,
            "the kinds of effect disagree with the effects",
            None,
        )?;
        super::copy::check_copies(self, s)?;
        check(
            rules == self.rules,
            "the players' rules disagree with the effects",
            None,
        )
    }

    /// The first of: an effect on an object or a set that is no permission to cast, then
    /// a permission, then a rule change on a player, an extra turn, one held by a
    /// control of a player, a damage change and a source of this turn's damage. That
    /// order and these words are what saves hold for them: a permission is said by its player
    /// and card, not by what granted it, and a rule change by its player, not by the card it
    /// came from.
    fn lingering(&self, s: &State<L>, t: &GameTable) -> Option<String> {
        let name = |slot: L::Slot| t.def(s.card(slot)).name;
        let on_objects = self.entries.iter().find_map(|e| {
            let on = match (e.affected, e.payload) {
                // A save says a copy by its permanent's exceptions, and a permission by its
                // player and card. It has no way to say the words that a token's text was changed
                // to ([`crate::additions::Addition::read_words`]).
                (Affects::Object { .. }, Payload::Copy(values))
                    if values.words_kept() == AS_PRINTED =>
                {
                    return None;
                }
                (Affects::Object { .. }, Payload::CopiedInherited(..) | Payload::Cast(_))
                | (Affects::Player(_) | Affects::Game, _) => {
                    return None;
                }
                (Affects::Object { slot, .. }, _) => name(slot).to_owned(),
                (Affects::Set(set), _) => {
                    format!("{} permanents", self.sets.members(set).count())
                }
            };
            Some(format!(
                "an effect of {} on {on} lasting {}",
                t.def(e.source).name,
                e.duration.words()
            ))
        });
        let permission = || {
            self.entries
                .iter()
                .find_map(|e| match (e.affected, e.payload) {
                    (Affects::Object { slot, .. }, Payload::Cast(terms)) => Some(format!(
                        "player {}'s permission to cast {}",
                        terms.player.get(),
                        name(slot)
                    )),
                    _ => None,
                })
        };
        let rule_change = || {
            self.entries.iter().find_map(|e| {
                let (player, rule) = e.stated_player_rule()?;
                let lasting = match e.duration.seated() {
                    Some((SeatBoundKind::NextTurn, theirs)) if theirs == player => {
                        "until their next turn".to_owned()
                    }
                    Some((SeatBoundKind::NextEndStep, theirs)) if theirs == player => {
                        "until their next end step".to_owned()
                    }
                    _ => e.duration.words(),
                };
                Some(format!(
                    "player {} {} {lasting}",
                    player.get(),
                    t.rule(rule).words()
                ))
            })
        };
        let extra_turn = || {
            let (_, extra) = self.next_extra_turn()?;
            let player = extra.player.get();
            Some(format!("a pending extra turn for player {player}"))
        };
        let damage = || {
            let e = (self.entries.iter()).find(|e| matches!(e.payload, Payload::Damage(_)))?;
            let Affects::Player(player) = e.affected else {
                return None;
            };
            Some(format!(
                "a change by {} of the damage player {} is dealt {}",
                t.def(e.source).name,
                player.get(),
                e.duration.words()
            ))
        };
        let replacing = || {
            let mut found = self.of(Kinds::REPLACING).iter();
            let e = found.find(|e| e.payload.kind() == Kinds::REPLACING)?;
            let Affects::Player(player) = e.affected else {
                return None;
            };
            Some(format!(
                "a replacement effect that {} started for player {} {}",
                t.def(e.source).name,
                player.get(),
                e.duration.words()
            ))
        };
        on_objects
            .or_else(permission)
            .or_else(rule_change)
            .or_else(extra_turn)
            .or_else(|| self.held_turn_words())
            .or_else(damage)
            .or_else(replacing)
            .or_else(|| self.turn_note_words(t))
            .or_else(|| self.sheet_words())
    }
}

impl<L: Layout> Relayout for ContinuousEffect<L> {
    type In<M: Layout> = ContinuousEffect<M>;

    fn relayout<M: Layout>(&self) -> ContinuousEffect<M> {
        ContinuousEffect {
            source: card(self.source),
            timestamp: self.timestamp,
            duration: self.duration,
            affected: match self.affected {
                Affects::Object {
                    slot: affected,
                    incarnation,
                } => Affects::Object {
                    slot: slot(affected),
                    incarnation,
                },
                Affects::Player(player) => Affects::Player(player),
                Affects::Set(set) => Affects::Set(set.relayout()),
                Affects::Game => Affects::Game,
            },
            payload: self.payload.relayout(),
        }
    }
}

impl<L: Layout> Relayout for Effects<L> {
    type In<M: Layout> = Effects<M>;

    fn relayout<M: Layout>(&self) -> Effects<M> {
        Effects {
            entries: queue(self.entries.as_slice(), ContinuousEffect::relayout),
            sets: self.sets.relayout(),
            kinds: self.kinds,
            rules: per_player(&self.rules, |&rules| rules, || Rules::NONE),
        }
    }
}

impl<L: Layout> Effects<L> {
    /// [`State::begin_awaited_turn`], out of line.
    #[cold]
    #[inline(never)]
    fn begin_awaited_turn(&mut self, player: Seat) {
        for entry in self.entries.as_mut_slice() {
            if entry.duration == Duration::during_next_turn(player) {
                entry.duration = Duration::EndOfTurn;
                if let Some((whose, rule)) = entry.player_rule() {
                    self.rules[whose.index()] = self.rules[whose.index()].with(rule);
                }
            }
        }
    }
}

impl<L: Layout> State<L> {
    /// Makes every continuous effect that lasts for `from` last for `to` instead, as the
    /// rules call it when a duration's waiting part is over: "until the end of your next
    /// turn" becomes "until end of turn" as that turn begins (see CR 611.2a). It ends
    /// nothing and changes no layer input, so the layer results stay current.
    #[cold]
    #[inline(never)]
    pub fn shorten(&mut self, from: Duration, to: Duration) {
        for entry in self.effects.entries.as_mut_slice() {
            if entry.duration == from {
                entry.duration = to;
            }
        }
    }

    /// Has every rule change that waited for `player`'s next turn apply until that turn ends, as
    /// it begins ([`Duration::during_next_turn`], and see CR 611.2a). A turn that is skipped never
    /// begins. With no effect that changes a rule live, one AND.
    #[inline]
    pub fn begin_awaited_turn(&mut self, player: Seat) {
        if self.effects.kinds.0 & Kinds::RULE != 0 {
            self.effects.begin_awaited_turn(player);
        }
    }

    /// Has every rule change that waited for a turn of whoever controls the permanent it is on
    /// apply from the turn that is beginning ([`Duration::ControllersNextTurn`], and see
    /// CR 611.2a): those on the permanents the active player controls now, once the layers have
    /// settled who controls each. [`State::settle_controllers_turn`] says later in the turn
    /// whether each ends with it.
    #[cold]
    #[inline(never)]
    pub fn begin_controllers_turn(&mut self) {
        self.shorten_controlled(Duration::ControllersNextTurn, Duration::ControllersTurn);
    }

    /// Settles every rule change that began to apply with this turn because the active player
    /// controlled the permanent it is on ([`Duration::ControllersTurn`]), as the turn's first
    /// declare attackers step begins, or in the cleanup step of a turn that had none. One on a
    /// permanent that player still controls lasts until end of turn. One on a permanent that
    /// another player has gained control of waits for that player's next turn: the rulings on such
    /// a requirement to attack say that if the creature changes controllers before it has the
    /// chance to attack, the requirement applies during its new controller's next turn.
    #[cold]
    #[inline(never)]
    pub fn settle_controllers_turn(&mut self) {
        self.shorten_controlled(Duration::ControllersTurn, Duration::EndOfTurn);
        self.shorten(Duration::ControllersTurn, Duration::ControllersNextTurn);
    }

    /// Has every rule change that waited for this combat phase apply until it ends, as a combat
    /// phase of the active player's turn begins ([`Duration::ControllersNextCombat`]): those on
    /// the permanents that player controls now (see CR 611.2a).
    #[cold]
    #[inline(never)]
    pub fn begin_awaited_combat(&mut self) {
        self.shorten_controlled(Duration::ControllersNextCombat, Duration::EndOfCombat);
    }

    /// Makes every effect that lasts for `from`, on a permanent the active player controls now,
    /// last for `to` instead ([`State::shorten`]).
    #[cold]
    #[inline(never)]
    fn shorten_controlled(&mut self, from: Duration, to: Duration) {
        for index in 0..self.effects.entries.len() {
            let entry = self.effects.entries.as_slice()[index];
            if entry.duration == from
                && let Affects::Object { slot, .. } = entry.affected
                && self.is_active(self.controller(slot))
            {
                self.effects.entries.as_mut_slice()[index].duration = to;
            }
        }
    }

    /// Adds `ModifyPt(p, t)` into an existing `ModifyPt` entry from `source` on `object` with
    /// the same `duration` when both sums fit in [`Layout::Pt`]. Layer 7c additions commute
    /// with one another and timestamps order effects only within a layer (see
    /// [CR 613.4c](https://yawgatog.com/resources/magic-rules/#R6134c) and see
    /// [CR 613.7](https://yawgatog.com/resources/magic-rules/#R6137)), so merging repeated
    /// bonuses from one source leaves layer results unchanged while keeping the Effects store
    /// from filling up. Out of line so [`State::start_effect`] stays small for every other
    /// effect.
    #[inline(never)]
    pub(super) fn merge_modify_pt(
        &mut self,
        source: L::Card,
        object: ObjectRef<L>,
        duration: Duration,
        p: L::Pt,
        t: L::Pt,
    ) -> bool {
        if self.effects.kinds.0 & Kinds::LAYER == 0 {
            return false;
        }
        debug_assert!(self.is_current(object));
        let affected = Affects::object(object);
        for entry in self.effects.entries.as_mut_slice() {
            if entry.source == source
                && entry.affected == affected
                && entry.duration == duration
                && let Payload::Layer(LayerChange::ModifyPt(a, b)) = entry.payload
                && let Some(np) = a.checked_add(p)
                && let Some(nt) = b.checked_add(t)
            {
                entry.payload = Payload::Layer(LayerChange::ModifyPt(np, nt));
                self.flags.derived_dirty = true;
                return true;
            }
        }
        false
    }

    /// Starts `effect` without merging into an existing `ModifyPt` entry: for differential
    /// tests that compare merged and unmerged Effects stores.
    #[doc(hidden)]
    #[inline]
    pub fn start_effect_unmerged(
        &mut self,
        source: L::Card,
        effect: Continuous<L>,
        duration: Duration,
    ) -> Result<(), Full> {
        let timestamp = self.take_timestamp();
        self.push_effect(source, effect, duration, timestamp)
    }

    /// Ends each permission of [`Duration::UntilAnotherExiled`] on a card exiled with `source`
    /// other than the cards of `exiled`, which `source` has just exiled. The cards name their
    /// source ([`crate::Memo::ExiledWith`]), so another object's permissions go on. Out of
    /// line: only a game with a card that grants such a permission calls it.
    #[cold]
    #[inline(never)]
    pub fn end_until_another_exiled(&mut self, source: ObjectRef<L>, exiled: Bitboard<L::Slot>) {
        let earlier = self.linked(LinkKind::ExiledWith, source) & !exiled;
        let done = self.effects.end(|e| {
            e.duration != Duration::UntilAnotherExiled
                || !(e.affected.as_object()).is_some_and(|card| earlier.contains(card.slot))
        });
        self.settle_ended(done);
    }

    /// Whether any layer-changing continuous effect is live in the store. One AND.
    #[inline]
    pub(crate) fn has_layer_effects(&self) -> bool {
        self.effects.kinds.0 & Kinds::LAYER != 0
    }
}
/// Whether `payload` may appear on [`Affects::Player`].
fn is_player_payload<L: Layout>(payload: Payload<L>) -> bool {
    matches!(
        payload,
        Payload::Rule(_)
            | Payload::RuleBy(..)
            | Payload::RuleWith(..)
            | Payload::RuleAmong(..)
            | Payload::RuleWords(..)
            | Payload::Prevent(_)
            | Payload::Control(..)
            | Payload::ExtraTurn(..)
            | Payload::InPhase(..)
            | Payload::Damage(_)
            | Payload::Replacing(_)
            | Payload::ReplacingAbout(..)
            | Payload::ReplacingFor(..)
            | Payload::NextDraw(_)
            | Payload::NextLoss(_)
            | Payload::OneTime(_)
            | Payload::DamageSource(_)
            | Payload::DamageToPlayer(..)
            | Payload::KnownSticker { .. }
            // What a source dealt while the player controlled it.
            | Payload::DamageBy(..)
            | Payload::TurnFact(
                super::damage_sources::TurnFact::DamageTakenFrom(..)
                    | super::damage_sources::TurnFact::Enlisted(_)
                    | super::damage_sources::TurnFact::HadToAttack(_)
                    | super::damage_sources::TurnFact::CouldAttack(_)
                    | super::damage_sources::TurnFact::TurnedUp(_)
                    | super::damage_sources::TurnFact::Visited(_)
                    | super::damage_sources::TurnFact::Attacked(..)
                    | super::damage_sources::TurnFact::Regenerated(..)
                    | super::damage_sources::TurnFact::WasBlocked(_)
                    | super::damage_sources::TurnFact::SpellDamage(..)
                    | super::damage_sources::TurnFact::PlayerDamagedBy(..)
                    | super::damage_sources::TurnFact::PermanentDamagedBy(..)
                    | super::damage_sources::TurnFact::CastMatching(..)
                    | super::damage_sources::TurnFact::ActionTaken(..)
            )
            | Payload::SpellCast(..)
            | Payload::SpellResolved(_)
            | Payload::CastOncePerType(..)
            | Payload::Sheet { .. }
    )
}
