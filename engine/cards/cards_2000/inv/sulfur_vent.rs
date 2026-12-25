// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfur Vent
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {T}, Sacrifice this land: Add {U}{R}.
// End of the generated card header.
// Provisional (unread 328e823d8d31, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulfurVent
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::one(ManaColor::Blue), Term::one(ManaColor::Red)],
        ),
    ])
    .card();
