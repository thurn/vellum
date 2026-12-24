// Generated from the card store by `just card header`: notes go below the end marker.
//! Valgavoth's Lair
//! Enchantment Land
//!
//! Hexproof
//! This land enters tapped. As it enters, choose a color.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValgavothsLair
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();
