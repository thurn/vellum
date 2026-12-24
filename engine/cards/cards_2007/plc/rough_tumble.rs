// Generated from the card store by `just card header`: notes go below the end marker.
//! Rough {1}{R}
//! Sorcery
//!
//! Rough deals 2 damage to each creature without flying.
//!
//! Tumble {5}{R}
//! Sorcery
//!
//! Tumble deals 6 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 54ab6dda0452, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RoughTumble,
    PrintedShape::Rough,
    &[
        Printed::Rough.abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(2),
        })]),
        Printed::Tumble.abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::Fixed(6),
        })]),
    ],
);
