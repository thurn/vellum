// Generated from the card store by `just card header`: notes go below the end marker.
//! Sweltering Suns {1}{R}{R}
//! Sorcery
//!
//! Sweltering Suns deals 3 damage to each creature.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft c439d7dcd386: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwelteringSuns
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(3),
        }),
        Ability::cycling(mana("{3}")),
    ])
    .card();
