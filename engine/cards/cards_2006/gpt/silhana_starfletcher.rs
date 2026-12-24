// Generated from the card store by `just card header`: notes go below the end marker.
//! Silhana Starfletcher {2}{G}
//! Creature — Elf Druid Archer, 1/3
//!
//! Reach (This creature can block creatures with flying.)
//! As this creature enters, choose a color.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Provisional (unread 453372cab183, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilhanaStarfletcher
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();
