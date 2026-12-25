// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinder Farm
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {T}, Sacrifice this land: Add {R}{W}.
// End of the generated card header.
// Provisional (unread 456c8033a7d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinderFarm
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::one(ManaColor::Red), Term::one(ManaColor::White)],
        ),
    ])
    .card();
