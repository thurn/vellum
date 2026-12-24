// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire Shade {1}{B}
//! Creature — Shade, 1/1
//!
//! {B}, Sacrifice a Swamp: Put a +1/+1 counter on this creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 311b7a571a86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireShade
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Swamp))],
    ))
    .as_a_sorcery()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
