//! The two halves an entry of the Effects store keeps of a [`Continuous`]: what it affects
//! ([`Affects`]) and what it does ([`Payload`]).
//!
//! Implements: none. Splits an effect as it starts.

use super::control::Controlling;
use super::{Affects, Continuous, OneTime, Payload};
use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::object::ObjectRef;

/// Who a rule of the game is changed for, or asked about ([`crate::state::State::rule_applies`]):
/// a player, or one object for a rule about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subject<L: Layout = Small> {
    /// One player: "you may", "target player can't".
    Player(Seat),
    /// One object, as it was when the effect began or as it is asked about.
    Object(ObjectRef<L>),
}

impl<L: Layout> Subject<L> {
    /// The side of an entry that is about it.
    #[inline]
    pub(super) fn stored(self) -> Affects<L> {
        match self {
            Subject::Player(player) => Affects::Player(player),
            Subject::Object(object) => Affects::object(object),
        }
    }
}

impl<L: Layout> Continuous<L> {
    /// What it affects: an object, a player, or the game as a whole.
    #[inline]
    pub fn affected(self) -> Affects<L> {
        match self {
            Continuous::Layer(permanent, _)
            | Continuous::Regeneration(permanent, _)
            | Continuous::EntryChoice(permanent, _)
            | Continuous::RulesText(permanent, _)
            | Continuous::ManaOf(permanent, _)
            | Continuous::NextTimeOf(permanent, _) => Affects::object(permanent.into()),
            Continuous::Cost(spell, _)
            | Continuous::EntersWith(spell, ..)
            | Continuous::EntersWithBy(spell, _)
            | Continuous::ControlAsItResolves { spell, .. } => Affects::object(spell.into()),
            Continuous::Move(object, _)
            | Continuous::Cast(object, _)
            | Continuous::CastExiledWith(object, _)
            | Continuous::Copy(object, _)
            | Continuous::Text(object, _)
            | Continuous::CardAbility(object, _)
            | Continuous::CardJumpStart(object)
            | Continuous::CardBarred(object)
            | Continuous::CardEscape(object, _)
            | Continuous::Sticker(object, ..)
            | Continuous::StickerHeir(object, _)
            | Continuous::RuleWith(object, ..) => Affects::object(object),
            Continuous::Rule(subject, _)
            | Continuous::RuleBy(subject, ..)
            | Continuous::DamageTo(subject, _)
            | Continuous::Prevent(subject, _) => subject.stored(),
            Continuous::Control { controlled, .. } => Affects::Player(controlled),
            Continuous::ExtraTurn(player, ..)
            | Continuous::InPhase(player, ..)
            | Continuous::Damage(player, _)
            | Continuous::Replacing(player, _)
            | Continuous::ReplacingAbout(player, ..)
            | Continuous::ReplacingFor(player, ..)
            | Continuous::NextDraw(player, _)
            | Continuous::NextLoss(player, _)
            | Continuous::SkipNext(player, _)
            | Continuous::KeepTapped(player, ..)
            | Continuous::DamageToPlayer(player, ..)
            | Continuous::PlayerRuleWith(player, ..)
            | Continuous::SpellCast(player, ..)
            | Continuous::SpellResolved(player, _)
            | Continuous::DamageSource(player, _)
            | Continuous::ControlledDamageBy(player, ..)
            | Continuous::Sheet(player, ..)
            | Continuous::KnownSticker(_, player, _)
            | Continuous::CastOncePerType(player, _) => Affects::Player(player),
            Continuous::Mana(_) | Continuous::DamageBy(..) | Continuous::Lingering(_) => {
                Affects::Game
            }
            Continuous::TurnFact(affected, _) => affected,
        }
    }

    /// What it does, as an entry keeps it.
    #[inline]
    pub(super) fn payload(self) -> Payload<L> {
        match self {
            Continuous::Layer(_, change) => Payload::Layer(change),
            Continuous::Move(_, replacement) => Payload::Move(replacement),
            Continuous::Rule(_, rule) => Payload::Rule(rule),
            Continuous::RuleBy(_, rule, by) => Payload::RuleBy(rule, by),
            Continuous::Cast(_, terms) => Payload::Cast(terms),
            Continuous::CastExiledWith(_, terms) => Payload::CastExiledWith(terms),
            Continuous::Cost(_, change) => Payload::Cost(change),
            Continuous::Regeneration(_, then) => Payload::Regeneration(then),
            Continuous::Prevent(_, shield) => Payload::Prevent(shield),
            Continuous::Copy(_, values) => Payload::Copy(values),
            Continuous::Text(_, change) => Payload::Text(change),
            Continuous::RulesText(_, values) => Payload::RulesText(values),
            Continuous::Control {
                controller, span, ..
            } => Payload::Control(controller, Controlling::Waiting(span)),
            Continuous::ControlAsItResolves {
                controlled,
                controller,
                ..
            } => Payload::Control(controller, Controlling::AsItResolves(controlled)),
            Continuous::ExtraTurn(_, trigger, rule) => Payload::ExtraTurn(trigger, rule),
            Continuous::Mana(effect) | Continuous::ManaOf(_, effect) => Payload::Mana(effect),
            Continuous::RuleWith(_, rule, other) | Continuous::PlayerRuleWith(_, rule, other) => {
                Payload::RuleWith(rule, other)
            }
            Continuous::InPhase(_, rule, step) => Payload::InPhase(rule, step),
            Continuous::Damage(_, effect) | Continuous::DamageTo(_, effect) => {
                Payload::Damage(effect)
            }
            Continuous::EntersWith(_, kind, count) => Payload::EntersWith(kind, count),
            Continuous::EntersWithBy(_, restriction) => Payload::EntersWithBy(restriction),
            Continuous::Replacing(_, effect) => Payload::Replacing(effect),
            Continuous::ReplacingAbout(_, effect, about, x) => {
                Payload::ReplacingAbout(effect, about, x)
            }
            Continuous::ReplacingFor(_, effect, whom) => Payload::ReplacingFor(effect, whom),
            Continuous::NextDraw(_, instead) => Payload::NextDraw(instead),
            Continuous::NextLoss(_, instead) => Payload::NextLoss(instead),
            Continuous::DamageSource(_, source) => Payload::DamageSource(source),
            Continuous::DamageToPlayer(_, source, n, creatures) => {
                Payload::DamageToPlayer(source, n, creatures)
            }
            Continuous::DamageBy(source, n) | Continuous::ControlledDamageBy(_, source, n) => {
                Payload::DamageBy(source, n)
            }
            Continuous::TurnFact(_, fact) => Payload::TurnFact(fact),
            Continuous::SpellCast(_, values, names) => Payload::SpellCast(values, names),
            Continuous::SpellResolved(_, values) => Payload::SpellResolved(values),
            Continuous::CardAbility(_, grant) => Payload::CardAbility(grant),
            Continuous::CardJumpStart(_) => Payload::CardJumpStart,
            Continuous::CardBarred(_) => Payload::CardBarred,
            Continuous::CardEscape(_, n) => Payload::CardEscape(n),
            Continuous::CastOncePerType(_, source) => {
                Payload::CastOncePerType(source, vellum_card::Types::NONE)
            }
            Continuous::EntryChoice(_, values) => Payload::EntryChoice(values),
            Continuous::SkipNext(_, skip) => Payload::OneTime(OneTime::Skip(skip)),
            Continuous::KeepTapped(_, types, everyones) => Payload::OneTime(if everyones {
                OneTime::KeepAllTapped(types)
            } else {
                OneTime::KeepTapped(types)
            }),
            Continuous::NextTimeOf(_, what) => Payload::OneTime(what),
            Continuous::Lingering(what) => Payload::Lingering(what),
            Continuous::Sheet(_, instance, sheet) => Payload::Sheet { instance, sheet },
            Continuous::Sticker(_, id, after) => Payload::Sticker { id, after },
            Continuous::StickerHeir(_, holder) => Payload::StickerHeir(holder),
            Continuous::KnownSticker(of, owner, id) => Payload::KnownSticker { of, owner, id },
        }
    }
}
