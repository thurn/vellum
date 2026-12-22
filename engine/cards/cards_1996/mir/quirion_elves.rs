// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Elves {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! As this creature enters, choose a color.
//! {T}: Add {G}.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Phase draft d5662f3db838: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuirionElves
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();
