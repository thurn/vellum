// Generated from the card store by `just card header`: notes go below the end marker.
//! Manalith {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 3753f8f68b8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manalith
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
