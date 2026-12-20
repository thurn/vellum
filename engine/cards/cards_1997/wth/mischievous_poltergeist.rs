// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischievous Poltergeist {2}{B}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Pay 1 life: Regenerate this creature.
// End of the generated card header.
// Phase draft 639c847a14b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MischievousPoltergeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&regenerate(this()))
    ])
    .card();
