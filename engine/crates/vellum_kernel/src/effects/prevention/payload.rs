//! The payload of an effect carried from one layout to another.
//!
//! Implements: none. Copies the stored effects as they are.

use super::{Payload, Shield};
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::relayout::{Relayout, number, slot};

impl<L: Layout> Relayout for Payload<L> {
    type In<M: Layout> = Payload<M>;

    fn relayout<M: Layout>(&self) -> Payload<M> {
        match *self {
            Payload::Layer(change) => Payload::Layer(change.relayout()),
            Payload::Move(replacement) => Payload::Move(replacement),
            Payload::Rule(rule) => Payload::Rule(rule),
            Payload::RuleBy(rule, by) => Payload::RuleBy(rule, by),
            Payload::RuleWords(rule, words) => Payload::RuleWords(rule, words),
            Payload::Cast(terms) => Payload::Cast(terms),
            Payload::Cost(change) => Payload::Cost(change),
            Payload::Regeneration => Payload::Regeneration,
            Payload::Copy(values) => Payload::Copy(values.relayout()),
            Payload::EntryChoice(values) => Payload::EntryChoice(values.relayout()),
            Payload::SpellCast(values) => Payload::SpellCast(values.relayout()),
            Payload::Text(change) => Payload::Text(change),
            Payload::Control(controller, when) => Payload::Control(controller, when),
            Payload::InPhase(rule, step) => Payload::InPhase(rule, step),
            Payload::RuleWith(rule, other) => Payload::RuleWith(
                rule,
                ObjectRef {
                    slot: slot(other.slot),
                    incarnation: other.incarnation,
                },
            ),
            Payload::ExtraTurn(trigger, rule) => {
                Payload::ExtraTurn(trigger.map(|of| of.relayout()), rule)
            }
            Payload::Mana(effect) => Payload::Mana(effect),
            Payload::Damage(effect) => Payload::Damage(effect.relayout()),
            Payload::Replacing(effect) => Payload::Replacing(effect),
            Payload::ReplacingAbout(effect, about, x) => Payload::ReplacingAbout(
                effect,
                ObjectRef {
                    slot: slot(about.slot),
                    incarnation: about.incarnation,
                },
                number(x),
            ),
            Payload::NextDraw(next) => Payload::NextDraw(next.relayout()),
            Payload::OneTime(next) => Payload::OneTime(next),
            Payload::EntersWith(kind, count) => Payload::EntersWith(kind, number(count)),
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
            Payload::CardAbility(grant) => Payload::CardAbility(grant),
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
