// Generated from the card store by `just card header`: notes go below the end marker.
//! Signpost Scarecrow {4}
//! Artifact Creature — Scarecrow, 2/4
//!
//! Vigilance
//! {2}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread c8571e274837, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SignpostScarecrow
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::mana(
        Cost::mana(mana("{2}")),
        ManaSet::any_color(1),
    )])
    .card();
