// Generated from the card store by `just card header`: notes go below the end marker.
//! Gemstone Array {4}
//! Artifact
//!
//! {2}: Put a charge counter on this artifact.
//! Remove a charge counter from this artifact: Add one mana of any color.
// End of the generated card header.
// Provisional (unread d790b2d3ec54, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GemstoneArray
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
