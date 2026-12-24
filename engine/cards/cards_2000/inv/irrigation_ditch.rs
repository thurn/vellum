// Generated from the card store by `just card header`: notes go below the end marker.
//! Irrigation Ditch
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {T}, Sacrifice this land: Add {G}{U}.
// End of the generated card header.
// Provisional (unread 26bd68501124, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrrigationDitch
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
        ),
    ])
    .card();
