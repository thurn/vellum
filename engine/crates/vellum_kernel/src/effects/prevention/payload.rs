//! The payload of an effect carried from one layout to another.
//!
//! Implements: none. Copies the stored effects as they are.

use super::{Payload, Shield, ShieldFilter, ShieldFollow};
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::relayout::{Relayout, number, slot};
use crate::stack::AS_PRINTED;

impl<L: Layout> Payload<L> {
    /// The index by which it names the captured words that its text is read through
    /// ([`crate::State::capture_ability_words`]), or [`AS_PRINTED`] for one that keeps none.
    pub(crate) fn captured_words(&self) -> u8 {
        match *self {
            Payload::Copy(values) | Payload::RulesText(values) => values.words_kept(),
            Payload::Mana(effect) => effect.words,
            Payload::Damage(effect) => effect.words,
            Payload::Replacing(effect)
            | Payload::ReplacingAbout(effect, ..)
            | Payload::ReplacingFor(effect, _) => effect.words,
            Payload::Prevent(shield) => match shield.filter {
                ShieldFilter::Reflects(rider) => rider.words,
                ShieldFilter::DealsBack(rider) => rider.words,
                ShieldFilter::Source(chosen) | ShieldFilter::OtherPermanents(chosen) => {
                    chosen.filter().words
                }
                ShieldFilter::Permanents(at)
                | ShieldFilter::Sources(at)
                | ShieldFilter::Follows(ShieldFollow::GainLife(at)) => at.words,
                ShieldFilter::Any
                | ShieldFilter::CreatedBy(_)
                | ShieldFilter::Targeting { .. }
                | ShieldFilter::FromObject(_)
                | ShieldFilter::OfColor(_)
                | ShieldFilter::SourceOfColors(..)
                | ShieldFilter::OfCreatureType(_)
                | ShieldFilter::Then(_)
                | ShieldFilter::Linked(_)
                | ShieldFilter::DealsTo(_)
                | ShieldFilter::DealsToPlayer(_)
                | ShieldFilter::SourceDealsTo(_)
                | ShieldFilter::SourceDealsToPlayer(_)
                | ShieldFilter::ByObject(_)
                | ShieldFilter::InCombatWith(..)
                | ShieldFilter::Follows(_) => AS_PRINTED,
            },
            Payload::Layer(_)
            | Payload::Move(_)
            | Payload::Rule(_)
            | Payload::Cast(_)
            | Payload::CastExiledWith(_)
            | Payload::Cost(_)
            | Payload::Regeneration(_)
            | Payload::Text(_)
            | Payload::Control(..)
            | Payload::ExtraTurn(..)
            | Payload::RuleWith(..)
            | Payload::RuleAmong(..)
            | Payload::InPhase(..)
            | Payload::EntersWith(..)
            | Payload::EntersWithBy(_)
            | Payload::DamageSource(_)
            | Payload::CardAbility(_)
            | Payload::CardBarred
            | Payload::CardJumpStart
            | Payload::CardEscape(_)
            | Payload::CastOncePerType(..)
            | Payload::RuleBy(..)
            | Payload::DamageToPlayer(..)
            | Payload::DamageBy(..)
            | Payload::TurnFact(_)
            | Payload::SpellCast(..)
            | Payload::SpellResolved(_)
            | Payload::NextDraw(_)
            | Payload::NextLoss(_)
            | Payload::EntryChoice(_)
            | Payload::OneTime(_)
            | Payload::Sheet { .. }
            | Payload::Sticker { .. }
            | Payload::StickerHeir(_)
            | Payload::KnownSticker { .. }
            | Payload::Lingering(_)
            | Payload::CopiedInherited(..)
            | Payload::RuleWords(..) => AS_PRINTED,
        }
    }
}

impl<L: Layout> Relayout for Payload<L> {
    type In<M: Layout> = Payload<M>;

    #[allow(
        clippy::too_many_lines,
        reason = "One exhaustive match, an arm per payload."
    )]
    fn relayout<M: Layout>(&self) -> Payload<M> {
        match *self {
            Payload::Layer(change) => Payload::Layer(change.relayout()),
            Payload::Move(replacement) => Payload::Move(replacement),
            Payload::Rule(rule) => Payload::Rule(rule),
            Payload::RuleBy(rule, by) => Payload::RuleBy(rule, by),
            Payload::RuleWords(rule, words) => Payload::RuleWords(rule, words),
            Payload::Cast(terms) => Payload::Cast(terms.relayout()),
            Payload::CastExiledWith(terms) => Payload::CastExiledWith(terms.relayout()),
            Payload::Cost(change) => Payload::Cost(change),
            Payload::Regeneration(then) => Payload::Regeneration(then.map(|of| of.relayout())),
            Payload::Copy(values) => Payload::Copy(values.relayout()),
            Payload::CopiedInherited(x, creator) => {
                Payload::CopiedInherited(number(x), creator.map(crate::memos::Link::relayout))
            }
            Payload::EntryChoice(values) => Payload::EntryChoice(values.relayout()),
            Payload::SpellCast(values, names) => {
                Payload::SpellCast(values.relayout(), crate::relayout::relayout_changed(names))
            }
            Payload::SpellResolved(values) => Payload::SpellResolved(values.relayout()),
            Payload::Text(change) => Payload::Text(change),
            Payload::RulesText(values) => Payload::RulesText(values.relayout()),
            Payload::Control(controller, when) => Payload::Control(controller, when),
            Payload::InPhase(rule, step) => Payload::InPhase(rule, step),
            Payload::RuleWith(rule, other) => Payload::RuleWith(
                rule,
                ObjectRef {
                    slot: slot(other.slot),
                    incarnation: other.incarnation,
                },
            ),
            Payload::RuleAmong(rule, set, by) => Payload::RuleAmong(
                rule,
                set.map(super::super::LockedIn::relayout),
                by.map(|p| p.relayout()),
            ),
            Payload::ExtraTurn(trigger, rule) => {
                Payload::ExtraTurn(trigger.map(|of| of.relayout()), rule)
            }
            Payload::Mana(effect) => Payload::Mana(effect),
            Payload::Damage(effect) => Payload::Damage(effect.relayout()),
            Payload::Replacing(effect) => Payload::Replacing(effect),
            Payload::ReplacingFor(effect, whom) => Payload::ReplacingFor(effect, whom),
            Payload::ReplacingAbout(effect, about, x) => Payload::ReplacingAbout(
                effect,
                ObjectRef {
                    slot: slot(about.slot),
                    incarnation: about.incarnation,
                },
                number(x),
            ),
            Payload::NextDraw(next) => Payload::NextDraw(next.relayout()),
            Payload::NextLoss(next) => Payload::NextLoss(next.relayout()),
            Payload::OneTime(next) => Payload::OneTime(next),
            Payload::EntersWith(kind, count) => Payload::EntersWith(kind, number(count)),
            Payload::EntersWithBy(restriction) => Payload::EntersWithBy(restriction),
            Payload::DamageSource(source) => Payload::DamageSource(ObjectRef {
                slot: slot(source.slot),
                incarnation: source.incarnation,
            }),
            Payload::DamageToPlayer(source, amount, creatures) => Payload::DamageToPlayer(
                ObjectRef {
                    slot: slot(source.slot),
                    incarnation: source.incarnation,
                },
                number(amount),
                number(creatures),
            ),
            Payload::DamageBy(source, amount) => Payload::DamageBy(
                ObjectRef {
                    slot: slot(source.slot),
                    incarnation: source.incarnation,
                },
                number(amount),
            ),
            Payload::TurnFact(fact) => Payload::TurnFact(fact.relayout()),
            Payload::CardAbility(grant) => Payload::CardAbility(grant),
            Payload::CardJumpStart => Payload::CardJumpStart,
            Payload::CardBarred => Payload::CardBarred,
            Payload::CardEscape(n) => Payload::CardEscape(n),
            Payload::Lingering(what) => Payload::Lingering(what),
            Payload::Sheet { instance, sheet } => Payload::Sheet { instance, sheet },
            Payload::Sticker { id, after } => Payload::Sticker { id, after },
            Payload::StickerHeir(holder) => Payload::StickerHeir(ObjectRef {
                slot: slot(holder.slot),
                incarnation: holder.incarnation,
            }),
            Payload::KnownSticker { of, owner, id } => Payload::KnownSticker {
                of: ObjectRef {
                    slot: slot(of.slot),
                    incarnation: of.incarnation,
                },
                owner,
                id,
            },
            Payload::CastOncePerType(source, used) => Payload::CastOncePerType(
                ObjectRef {
                    slot: slot(source.slot),
                    incarnation: source.incarnation,
                },
                used,
            ),
            Payload::Prevent(Shield {
                limit,
                scope,
                filter,
            }) => Payload::Prevent(Shield {
                limit: limit.relayout(),
                scope,
                filter: filter.relayout(),
            }),
        }
    }
}
