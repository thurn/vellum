// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Thicket
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! Cycling {G} ({G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread ece03dd96270, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilThicket
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::cycling(mana("{G}")),
    ])
    .card();
