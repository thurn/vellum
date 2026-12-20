// Generated from the card store by `just card header`: notes go below the end marker.
//! Marrow Bats {4}{B}
//! Creature — Bat Skeleton, 4/1
//!
//! Flying
//! Pay 4 life: Regenerate this creature.
// End of the generated card header.
// Phase draft 478616bd02ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarrowBats
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(4)])).effect(&regenerate(this()))
    ])
    .card();
