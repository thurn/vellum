// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Creeper {1}{B}
//! Creature — Zombie, 2/1
//!
//! Sacrifice this creature: Exile target card from a graveyard.
// End of the generated card header.
// Phase draft b98942758ef8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptCreeper
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .card();
