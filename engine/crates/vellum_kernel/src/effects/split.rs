//! What the Effects store does as tokens leave a stack for a slot of their own
//! ([`State::split_token_stack`]) and as two tokens join in one ([`State::coalesce_tokens`]): which
//! entries name every token of a stack, and which name one object.
//!
//! Implements: none. Keeps the entries about each token of a stack alike.

use super::damage_sources::TurnFact;
use super::{Affects, ContinuousEffect, Effects, LayerChange, Payload};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{ObjectRef, State};

/// The object that an entry names beside what it affects, by what becomes of the entry as that
/// object leaves a stack or joins one.
enum Names<L: Layout> {
    /// None, or none that can be a token on the battlefield.
    Nothing,
    /// Each token of the stack `of` alike. The payload is the same about the other object that
    /// [`Payload::names`] was asked for.
    Each {
        of: ObjectRef<L>,
        renamed: Payload<L>,
    },
    /// One object, which a second entry must not name as well: the source of an ability, or the
    /// source of damage that a player chose. A second entry would take a second turn, or prevent,
    /// redirect or replace twice. [`State::named`] gives it, except where it is listed here.
    One(Option<ObjectRef<L>>),
}

impl<L: Layout> TurnFact<L> {
    /// Which object the fact names, and the same fact of `to`.
    fn names(self, to: ObjectRef<L>) -> Names<L> {
        let fact = match self {
            TurnFact::DamageTakenFrom(_, amount) => TurnFact::DamageTakenFrom(to, amount),
            TurnFact::EnteredWithAbility(_, card, ability) => {
                TurnFact::EnteredWithAbility(to, card, ability)
            }
            TurnFact::Enlisted(_) => TurnFact::Enlisted(to),
            TurnFact::HadToAttack(_) => TurnFact::HadToAttack(to),
            TurnFact::Blocked(_, player) => TurnFact::Blocked(to, player),
            TurnFact::CouldAttack(_) => TurnFact::CouldAttack(to),
            TurnFact::TurnedUp(_) => TurnFact::TurnedUp(to),
            TurnFact::Regenerated(_, times) => TurnFact::Regenerated(to, times),
            TurnFact::WasBlocked(_) => TurnFact::WasBlocked(to),
            TurnFact::Damaged(_) => TurnFact::Damaged(to),
            TurnFact::MarkedBy(_, amount, turns) => TurnFact::MarkedBy(to, amount, turns),
            TurnFact::ActionTaken(_, card, ability) => TurnFact::ActionTaken(to, card, ability),
            TurnFact::GrantTriggered(_, card, ability) => {
                TurnFact::GrantTriggered(to, card, ability)
            }
            TurnFact::PermanentDamagedBy(_, number, amount) => {
                TurnFact::PermanentDamagedBy(to, number, amount)
            }
            // The object it names is the one it affects, so it is renamed with that
            // ([`ContinuousEffect::moved_to`]).
            TurnFact::GreatestExiled(..)
            // One note for all the attackers or sources there were, of which it names the first.
            | TurnFact::Attacked(..)
            | TurnFact::PlayerDamagedBy(..) => return Names::One(None),
            // A spell or an Attraction.
            TurnFact::SpellDamage(..) | TurnFact::Visited(_) | TurnFact::CastMatching(..) => {
                return Names::Nothing;
            }
        };
        Names::Each {
            of: self.named(),
            renamed: Payload::TurnFact(fact),
        }
    }
}

impl<L: Layout> Payload<L> {
    /// Which object the payload names, and the same payload about `to`. Every payload is listed,
    /// so that a new one says what a split and a merge do with it.
    fn names(self, to: ObjectRef<L>) -> Names<L> {
        let (of, renamed) = match self {
            Payload::TurnFact(fact) => return fact.names(to),
            Payload::DamageSource(source) => (source, Payload::DamageSource(to)),
            // What is noted is what each token of the stack dealt.
            Payload::DamageToPlayer(source, dealt, creatures) => {
                (source, Payload::DamageToPlayer(to, dealt, creatures))
            }
            Payload::DamageBy(source, dealt) => (source, Payload::DamageBy(to, dealt)),
            Payload::RuleWith(rule, other) => (other, Payload::RuleWith(rule, to)),
            Payload::Regeneration(_)
            | Payload::Prevent(_)
            | Payload::ExtraTurn(..)
            | Payload::Damage(_) => return Names::One(None),
            Payload::Layer(LayerChange::LendCard { one, .. }) => {
                return Names::One(one.and_then(|one| one.granter));
            }
            Payload::NextDraw(next) | Payload::NextLoss(next) => return Names::One(next.by),
            Payload::ReplacingAbout(_, about, _) => return Names::One(Some(about)),
            Payload::CastOncePerType(source, _) => return Names::One(Some(source)),
            Payload::RuleAmong(_, _, by) => return Names::One(by.map(ObjectRef::from)),
            // A card with stickers, and a permanent that has left.
            Payload::CopiedInherited(..)
            | Payload::StickerHeir(_)
            | Payload::KnownSticker { .. }
            | Payload::Layer(_)
            | Payload::Move(_)
            | Payload::Rule(_)
            | Payload::Cast(_)
            | Payload::CastExiledWith(_)
            | Payload::Cost(_)
            | Payload::Copy(_)
            | Payload::Text(_)
            | Payload::Control(..)
            | Payload::Mana(_)
            | Payload::InPhase(..)
            | Payload::EntersWith(..)
            | Payload::EntersWithBy(_)
            | Payload::Replacing(_)
            | Payload::CardAbility(_)
            | Payload::RuleBy(..)
            | Payload::SpellCast(..)
            | Payload::SpellResolved(_)
            | Payload::EntryChoice(_)
            | Payload::OneTime(_)
            | Payload::ReplacingFor(..)
            | Payload::RuleWords(..)
            | Payload::CardJumpStart
            | Payload::CardEscape(_)
            | Payload::RulesText(_)
            | Payload::Lingering(_)
            | Payload::CardBarred
            | Payload::Sheet { .. }
            | Payload::Sticker { .. } => return Names::Nothing,
        };
        Names::Each { of, renamed }
    }

    /// This payload to compare with one on another object: a note that names the object it is on
    /// names none, since each of two alike objects noted the same of itself.
    pub(super) fn of_itself(self) -> Self {
        if let Payload::TurnFact(TurnFact::GreatestExiled(_, value)) = self {
            Payload::TurnFact(TurnFact::GreatestExiled(ObjectRef::default(), value))
        } else {
            self
        }
    }

    /// This payload about the tokens `to`, which have just left the stack `from`, if it names each
    /// token of that stack.
    fn of_split(self, from: ObjectRef<L>, to: ObjectRef<L>) -> Option<Self> {
        match self.names(to) {
            Names::Each { of, renamed } if of == from => Some(renamed),
            Names::Each { .. } | Names::One(_) | Names::Nothing => None,
        }
    }
}

impl<L: Layout> ContinuousEffect<L> {
    /// Whether it affects the object in `slot` alone.
    fn is_on(&self, slot: L::Slot) -> bool {
        matches!(self.affected, Affects::Object { slot: on, .. } if on == slot)
    }

    /// This entry, which is on one object, on the tokens `to` instead.
    fn moved_to(mut self, to: ObjectRef<L>) -> Self {
        self.affected = Affects::object(to);
        // Each token of the stack noted it.
        if let Payload::TurnFact(TurnFact::GreatestExiled(noter, _)) = &mut self.payload {
            *noter = to;
        }
        self
    }
}

/// A `LAYER` entry whose index changed or that was duplicated by [`Effects::split`].
pub(crate) struct LayerShift {
    pub(crate) old: usize,
    pub(crate) new: usize,
    pub(crate) duplicated: bool,
}

impl<L: Layout> Effects<L> {
    /// Has each entry that affects or names the token stack `from` affect or name `to` too, tokens
    /// that have just left it: each token of a stack that dealt damage dealt it, and an effect on
    /// the stack is on each token. No player's count of sources changes, since each token was
    /// counted as the stack dealt the damage. Says whether `to` is now affected, and when
    /// `track_layers` is true, records every `LAYER` entry (`State::layer_effects`) whose index
    /// changed or that was duplicated.
    ///
    /// A new entry stands right after the one it repeats, so that the effects on the two began in
    /// one order ([`super::EffectsOn`]).
    pub(crate) fn split(
        &mut self,
        from: ObjectRef<L>,
        to: ObjectRef<L>,
        track_layers: bool,
    ) -> Result<(bool, Vec<LayerShift>), Full> {
        let mut affected = self.sets.clone_slot(from.slot, to.slot);
        let mut next = 0;
        let mut old_layer = 0usize;
        let mut new_layer = 0usize;
        let mut layer_shifts = Vec::new();
        while let Some(&entry) = self.entries.as_slice().get(next) {
            let is_layer = entry.layer_change().is_some();
            next += 1;
            let naming = (entry.payload.of_split(from, to))
                .map(|payload| ContinuousEffect { payload, ..entry });
            if let Some(naming) = naming {
                debug_assert!(naming.layer_change().is_none());
                self.entries.insert(next, naming)?;
                next += 1;
            }
            let duplicated = entry.is_on(from.slot);
            if duplicated {
                for entry in [Some(entry), naming].into_iter().flatten() {
                    self.entries.insert(next, entry.moved_to(to))?;
                    next += 1;
                }
                affected = true;
            }
            if is_layer {
                if track_layers && (old_layer != new_layer || duplicated) {
                    layer_shifts.push(LayerShift {
                        old: old_layer,
                        new: new_layer,
                        duplicated,
                    });
                }
                old_layer += 1;
                new_layer += 1 + usize::from(duplicated);
            }
        }
        Ok((affected, layer_shifts))
    }

    /// Whether every entry that names each token of the stack `from` has one that says the same of
    /// `to`: what [`Effects::split`] leaves, for the check of a split in debug builds.
    pub(crate) fn name_alike(&self, from: ObjectRef<L>, to: ObjectRef<L>) -> bool {
        let named_as = |from, to| {
            self.entries.iter().all(|entry| {
                (entry.payload.of_split(from, to)).is_none_or(|payload| {
                    self.entries
                        .iter()
                        .any(|other| *other == ContinuousEffect { payload, ..*entry })
                })
            })
        };
        named_as(from, to) && named_as(to, from)
    }
}

impl<L: Layout> State<L> {
    /// The objects now in their slots that an effect names: none of them may join a twin's stack.
    /// It has those that [`State::named`] leaves out because no list of candidates needs to tell
    /// them from a twin.
    pub(crate) fn named_by_effects(&self) -> Bitboard<L::Slot> {
        let mut named: Bitboard<L::Slot> = (self.effects.entries.iter())
            .filter_map(|entry| match entry.payload.names(ObjectRef::default()) {
                Names::Each { of, .. } => Some(of),
                Names::One(object) => object,
                Names::Nothing => None,
            })
            .filter(|&object| self.is_current(object))
            .map(|object| object.slot)
            .collect();
        for entry in self.effects.of(super::Kinds::COPIED_INHERITED) {
            if let Payload::CopiedInherited(_, Some(creator)) = entry.payload
                && creator.is(self.object_ref(creator.slot))
            {
                named.insert(creator.slot);
            }
        }
        named
    }
}
