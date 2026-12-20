// Generated from the card store by `just card header`: notes go below the end marker.
//! Visara the Dreadful {3}{B}{B}{B}
//! Legendary Creature — Gorgon, 5/5
//!
//! Flying
//! {T}: Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Phase draft 8817c65d849e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisaraTheDreadful
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&destroy_without_regeneration(target()))])
    .card();
