// Generated from the card store by `just card header`: notes go below the end marker.
//! Sire of Seven Deaths {7}
//! Creature — Eldrazi, 7/7
//!
//! Reach, first strike
//! Vigilance, menace
//! Trample, lifelink
//! Ward—Pay 7 life.
// End of the generated card header.
// Phase draft 653457d7caee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SireOfSevenDeaths
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::LIFELINK)
            .union(Keywords::MENACE)
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::ward(Cost::of_parts(&[CostPart::Life(7)]))])
    .card();
