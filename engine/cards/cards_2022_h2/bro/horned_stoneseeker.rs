// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Stoneseeker {1}{R}
//! Creature — Lizard, 2/2
//!
//! Menace
//! When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
//! When this creature leaves the battlefield, sacrifice a Powerstone.
// End of the generated card header.
// Phase draft dab3a6f96d57: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::HornedStoneseeker
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice_chosen(
            you(),
            Filter::Subtype(Subtype::Powerstone),
            1,
        )),
    ])
    .card()
    .creating(&[&POWERSTONE]);
