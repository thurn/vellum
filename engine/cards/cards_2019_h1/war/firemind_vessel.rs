// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemind Vessel {4}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add two mana of different colors.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremindVessel
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &[Term::different_colors(2)]),
    ])
    .card();
