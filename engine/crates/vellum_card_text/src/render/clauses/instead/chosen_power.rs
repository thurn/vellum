//! "[This spell] deals 3 damage to [target]. If you revealed a Dragon card or chose a Dragon as you
//! cast this spell, [it] deals damage equal to the power of that card or creature instead": damage
//! that an optional additional cost, which chooses one object, makes equal to that object's power.

use super::super::super::Ctx;
use super::super::super::filters::Kind;
use crate::cost::{CastingKind, CastingOption, CostAction, CostPart};
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// The two sentences of an alternative that a cost's choice decides: another target
    /// ([`Ctx::chosen_instead`]), or the power of what the cost chose.
    pub(super) fn instead_by_choice(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        self.chosen_instead(condition, then, otherwise)
            .or_else(|| self.chosen_power_instead(condition, then, otherwise))
    }

    /// The two sentences, where the face's additional cost chooses a card in hand or a permanent of
    /// one quality and the damage goes to the same place either way.
    fn chosen_power_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Paid(CastingKind::Additional),
            &Effect::DealDamage {
                to,
                amount: Amount::Power(Objects::Paid(CostAction::Choose)),
            },
            Some(instruction @ &Effect::DealDamage { to: same, .. }),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        let quality = self.face?.casting.iter().find_map(|option| {
            let CastingOption::Additional {
                parts:
                    [
                        CostPart::Choose(Objects::And(
                            Objects::All {
                                zone: Zone::Hand,
                                filter: Filter::All([quality, Filter::Whose(Players::You)]),
                            },
                            Objects::All {
                                zone: Zone::Battlefield,
                                filter: Filter::All([permanent, Filter::Whose(Players::You)]),
                            },
                        )),
                    ],
                ..
            } = option
            else {
                return None;
            };
            (quality == permanent).then_some(*quality)
        })?;
        if to != same {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let (card, permanent) = (Kind::Card(None), Kind::Permanent);
        clauses.push(format!(
            "if you revealed {} or chose {} as you cast this spell, {} deals damage equal to the \
             power of that card or creature instead",
            self.noun(quality, card).indefinite(card),
            self.noun(quality, permanent).indefinite(permanent),
            self.this,
        ));
        Some(clauses)
    }
}
