// Generated from the card store by `just card header`: notes go below the end marker.
//! Brain Weevil {3}{B}
//! Creature — Insect, 1/1
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Sacrifice this creature: Target player discards two cards. Activate only as a sorcery.
// End of the generated card header.
// Phase draft f8d4a6fef58e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrainWeevil
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .as_a_sorcery()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();
