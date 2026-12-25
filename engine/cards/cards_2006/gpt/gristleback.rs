// Generated from the card store by `just card header`: notes go below the end marker.
//! Gristleback {2}{G}
//! Creature — Boar Beast, 2/2
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Sacrifice this creature: You gain life equal to this creature's power.
// End of the generated card header.
// Provisional (unread 1558c5650d27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gristleback
    .abilities(&[
        Ability::bloodthirst(1),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
