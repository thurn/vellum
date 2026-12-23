// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurturing Peatland
//! Land
//!
//! {T}, Pay 1 life: Add {B} or {G}.
//! {1}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 63c81a477842: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NurturingPeatland
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet {
                colors: 0b01_0100,
                amount: 1,
            },
        ),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
