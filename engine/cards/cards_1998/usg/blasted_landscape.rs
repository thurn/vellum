// Generated from the card store by `just card header`: notes go below the end marker.
//! Blasted Landscape
//! Land
//!
//! {T}: Add {C}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread ab85046c016d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlastedLandscape
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
