// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Convert {2}
//! Artifact Creature — Phyrexian Myr, 2/1
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! {T}, Pay 2 life: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 77eca4415a93, rulings, ui): `just set debt` says what is left to settle.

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
