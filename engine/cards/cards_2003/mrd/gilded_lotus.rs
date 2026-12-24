// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Lotus {5}
//! Artifact
//!
//! {T}: Add three mana of any one color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GildedLotus
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(3))])
    .card();
