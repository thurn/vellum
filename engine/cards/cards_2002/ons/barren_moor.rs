// Generated from the card store by `just card header`: notes go below the end marker.
//! Barren Moor
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread e718351b2fe8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrenMoor
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::cycling(mana("{B}")),
    ])
    .card();
