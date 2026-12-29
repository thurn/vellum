//! A second branch or instruction that adds to the one already said: "[Instruction]. If
//! [condition], [this] also [more]." Each shape is written only where the base action is the
//! same with and without the condition.

use super::super::Ctx;
use super::super::words::number;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::{CounterKind, Modification, PutOnto, Recipients};

impl Ctx {
    /// "Ravaging Blaze also deals X damage to that creature's controller" (damage dealt at the
    /// same time as the creature's) and "that creature enters with two additional +1/+1
    /// counters on it", after the instruction both branches share.
    pub(super) fn adds_under(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let instruction = otherwise?;
        let addition = match (then, instruction) {
            (
                &Effect::DealDamage {
                    to: Recipients::Both(Players::ControllerOf(whose), to),
                    amount,
                },
                &Effect::DealDamage {
                    to: Recipients::Permanents(same @ Objects::Target(_)),
                    amount: same_amount,
                },
            ) if whose == same && to == same && amount == same_amount => {
                let damage = self.quantity(amount, "damage");
                format!(
                    "{} also deals {damage} to that creature's controller",
                    self.this_word()
                )
            }
            (&Effect::PutOntoBattlefield(more), &Effect::PutOntoBattlefield(base)) => {
                let &[(CounterKind::PlusOne, Amount::Fixed(count))] = more.counters else {
                    return None;
                };
                let plain = PutOnto {
                    counters: &[],
                    ..*more
                };
                if plain != *base || !matches!(base.objects, Objects::Target(_)) {
                    return None;
                }
                // One counter is "an additional counter", which this does not write.
                if count < 2 {
                    return None;
                }
                let count = number(count);
                format!("that creature enters with {count} additional +1/+1 counters on it")
            }
            _ => return None,
        };
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!("if {condition}, {addition}"));
        Some(clauses)
    }

    /// "Each other non-Aura enchantment you control is a creature ... each equal to its mana
    /// value": objects whose base size is their own mana value are said one at a time.
    pub(in crate::render) fn each_by_own_value(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
    ) -> Option<String> {
        const OWN: &Amount = &Amount::ManaValue(Objects::Those);
        let sized = modifications.contains(&Modification::SetBasePt(OWN, OWN));
        (sized && matches!(objects, Objects::Other(_))).then(|| self.objects(objects))
    }

    /// "Those creatures also gain vigilance": keywords for the same objects the instruction
    /// before pumped. Also "that creature also gains trample", of the target it just put
    /// counters on, if you gained life this turn.
    pub(super) fn those_also_gain(
        condition: Condition,
        previous: Option<&Effect>,
        then: &Effect,
        clauses: &mut [String],
    ) {
        if let (
            Some(&Effect::AddCounters {
                objects: countered @ Objects::Target(_),
                ..
            }),
            &Effect::Modify {
                objects,
                modifications: [Modification::AddKeywords(_)],
                ..
            },
        ) = (previous, then)
            && condition == Condition::GainedLifeThisTurn(Players::You)
            && countered == objects
            && let Some(first) = clauses.first_mut()
        {
            *first = first.replacen(" gains ", " also gains ", 1);
            return;
        }
        let (
            Some(&Effect::Modify {
                objects: pumped @ (Objects::All { .. } | Objects::This),
                modifications: [Modification::ModifyPt(..)],
                duration,
            }),
            &Effect::Modify {
                objects,
                modifications: [Modification::AddKeywords(_)],
                duration: same,
            },
        ) = (previous, then)
        else {
            return;
        };
        if pumped != objects || duration != same {
            return;
        }
        if let Some(first) = clauses.first_mut()
            && let Some(rest) = first.strip_prefix("creatures you control ")
        {
            *first = format!("those creatures also {rest}");
        }
        // "This creature also gains double strike": the same for the object with the ability.
        if pumped == Objects::This
            && let Some(first) = clauses.first_mut()
        {
            *first = first.replacen(" gains ", " also gains ", 1);
        }
    }
}
