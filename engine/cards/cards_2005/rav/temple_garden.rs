// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple Garden
//! Land — Forest Plains
//!
//! ({T}: Add {G} or {W}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Provisional (unread a4513e92cc74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleGarden
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
    ])
    .card();
