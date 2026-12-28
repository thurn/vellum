// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Immolation {3}{R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, blight X. X can't be greater than the greatest
//! toughness among creatures you control. (Put X -1/-1 counters on a creature you control.)
//! Soul Immolation deals X damage to each opponent and each creature they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static X_LIMIT: RuleChange = RuleChange::spell_x_at_most(&Amount::Greatest(
    Stat::Toughness,
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
));

pub static CARD: CardDef = Printed::SoulImmolation
    .additional_cost(&[CostPart::blight_x()])
    .abilities(&[
        Ability::rule_change(&X_LIMIT).on_the_stack(),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ),
            amount: Amount::X,
        }),
    ])
    .card();
