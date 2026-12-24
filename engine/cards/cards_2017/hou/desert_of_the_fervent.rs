// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert of the Fervent
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 0c1b4ab29fcf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertOfTheFervent
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::cycling(mana("{1}{R}")),
    ])
    .card();
