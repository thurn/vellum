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
// Phase draft 54ab6dda0452: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
