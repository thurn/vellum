// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathedral of War
//! Land
//!
//! This land enters tapped.
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 1c27ccb6a2fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CathedralOfWar
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::exalted(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
