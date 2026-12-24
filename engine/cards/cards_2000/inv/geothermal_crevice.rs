// Generated from the card store by `just card header`: notes go below the end marker.
//! Geothermal Crevice
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {T}, Sacrifice this land: Add {B}{G}.
// End of the generated card header.
// Provisional (unread 3a083b4ccb69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeothermalCrevice
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::one(ManaColor::Black), Term::one(ManaColor::Green)],
        ),
    ])
    .card();
