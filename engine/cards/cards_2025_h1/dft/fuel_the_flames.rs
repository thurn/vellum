// Generated from the card store by `just card header`: notes go below the end marker.
//! Fuel the Flames {2}{R}
//! Instant
//!
//! Fuel the Flames deals 2 damage to each creature.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 6e28ea14d80c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuelTheFlames
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(2),
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
