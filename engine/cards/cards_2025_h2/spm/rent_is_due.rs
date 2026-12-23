// Generated from the card store by `just card header`: notes go below the end marker.
//! Rent Is Due {W}
//! Enchantment
//!
//! At the beginning of your end step, you may tap two untapped creatures and/or Treasures you
//! control. If you do, draw a card. Otherwise, sacrifice this enchantment.
// End of the generated card header.
// Provisional (oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_AND_TREASURES: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Treasure),
]);

pub static CARD: CardDef = Printed::RentIsDue
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::tap_n(CREATURES_AND_TREASURES, 2)]),
            ),
            if_else(if_you_do(), &draw(you(), 1), &sacrifice(this())),
        ])),
    ])
    .card();
