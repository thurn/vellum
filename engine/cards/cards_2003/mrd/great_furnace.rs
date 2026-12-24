// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Furnace
//! Artifact Land
//!
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread afe0d3c73bca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatFurnace
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();
