// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Cave
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 3050f1f23884, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenCave
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::cycling(mana("{R}")),
    ])
    .card();
