// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbus Maze
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {W}. Activate only if you control an Island.
//! {T}: Add {U}. Activate only if you control a Plains.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbusMaze
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White))
            .if_you_control(&Filter::Subtype(Subtype::Island)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))
            .if_you_control(&Filter::Subtype(Subtype::Plains)),
    ])
    .card();
