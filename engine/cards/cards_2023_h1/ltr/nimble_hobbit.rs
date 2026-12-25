// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Hobbit {1}{W}
//! Creature — Halfling Peasant, 1/3
//!
//! Whenever this creature attacks, you may sacrifice a Food or pay {2}{W}. When you do, tap target
//! creature an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Sacrifice a Food or pay {2}{W}".
const FOOD_OR_MANA: Cost = Cost::of_parts(&[CostPart::OneOf(&[
    Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Food))]),
    Cost::mana(mana("{2}{W}")),
])]);

pub static CARD: CardDef = Printed::NimbleHobbit
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay_cost(you(), FOOD_OR_MANA),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::Tap(target())),
    ])
    .card();
