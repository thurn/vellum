// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Volley {R}
//! Sorcery
//!
//! Blazing Volley deals 1 damage to each creature your opponents control.
// End of the generated card header.
// Provisional (unread fd0d98bbd4f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingVolley
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
