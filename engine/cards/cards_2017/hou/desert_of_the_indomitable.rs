// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert of the Indomitable
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread be8fb64da3e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertOfTheIndomitable
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::cycling(mana("{1}{G}")),
    ])
    .card();
