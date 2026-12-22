// Generated from the card store by `just card header`: notes go below the end marker.
//! Starstorm {X}{R}{R}
//! Instant
//!
//! Starstorm deals X damage to each creature.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft d61ba5ed896a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Starstorm
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::X,
        }),
        Ability::cycling(mana("{3}")),
    ])
    .card();
