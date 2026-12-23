// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossroads Village
//! Land — Town
//!
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrossroadsVillage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();
