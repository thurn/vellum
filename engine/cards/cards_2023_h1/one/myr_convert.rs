// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Convert {2}
//! Artifact Creature — Phyrexian Myr, 2/1
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! {T}, Pay 2 life: Add one mana of any color.
// End of the generated card header.
// Phase draft 77eca4415a93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrConvert
    .abilities(&[
        Ability::toxic(1),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
