//! The words of additional costs that no keyword names and that may be paid any number of times
//! ([`CastingOption::Repeated`]), and of what each payment does.
//!
//! Implements: none. Writes Oracle text from card data.

use super::super::{Ctx, mana_text};
use crate::{Amount, CastingOption, Effect, Face, ManaCost, PaidAmount, Players};

/// The costs of `face` that may be paid any number of times.
fn costs(face: &Face) -> impl Iterator<Item = ManaCost> + '_ {
    face.casting.iter().filter_map(|option| {
        if let CastingOption::Repeated(cost) = *option {
            Some(cost)
        } else {
            None
        }
    })
}

/// "As an additional cost to cast this spell, you may pay {1}{R} and/or {1}{G} any number of
/// times."
pub(super) fn line(face: &Face) -> String {
    let costs: Vec<_> = costs(face).map(mana_text).collect();
    format!(
        "As an additional cost to cast this spell, you may pay {} any number of times.",
        costs.join(" and/or ")
    )
}

/// The sentence that `face` has for all of its costs ([`line`]), at the option `index` where the
/// first of them stands.
pub(super) fn line_at(face: &Face, index: usize) -> Option<String> {
    let first = |option: &CastingOption| matches!(option, CastingOption::Repeated(_));
    (face.casting.iter().position(first) == Some(index)).then(|| line(face))
}

impl Ctx {
    /// "{1}{G}", the cost at `index` among those that may be paid any number of times.
    pub(in crate::render) fn repeated_cost(&self, index: u8) -> String {
        (self.face)
            .and_then(|face| costs(face).nth(usize::from(index)))
            .map_or_else(|| "[cost]".to_owned(), mana_text)
    }

    /// The clauses of a spell with one target and another for each payment
    /// ([`crate::TargetSpec::counts_payments`]): "destroy target artifact", "for each additional {1}{R} you
    /// paid, destroy another target artifact", "for each additional {1}{G} you paid, destroy
    /// another target artifact, and you gain 1 life". The life is an instruction of its own that
    /// counts one of the costs.
    pub(in crate::render) fn effect_for_each_payment(&mut self, effect: &Effect) -> Vec<String> {
        let (first, others) = match effect {
            Effect::Sequence([first, others @ ..]) => (first, others),
            other => (other, &[][..]),
        };
        let said = self.effect(first).join(", then ");
        let another = said.replacen("target ", "another target ", 1);
        let mut clauses = vec![said];
        for index in 0..self.face.map_or(0, Face::repeated_costs) {
            let cost = self.repeated_cost(index);
            let gained: String = (others.iter())
                .filter_map(|other| match other {
                    Effect::GainLife {
                        player: Players::You,
                        amount: Amount::Paid(PaidAmount::TimesPaid(of)),
                    } if *of == index => Some(", and you gain 1 life"),
                    _ => None,
                })
                .collect();
            clauses.push(format!(
                "for each additional {cost} you paid, {another}{gained}"
            ));
        }
        clauses
    }
}
