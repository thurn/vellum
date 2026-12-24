// Generated from the card store by `just card header`: notes go below the end marker.
//! Starstorm {X}{R}{R}
//! Instant
//!
//! Starstorm deals X damage to each creature.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread d61ba5ed896a, rulings, ui): `just set debt` says what is left to settle.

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
