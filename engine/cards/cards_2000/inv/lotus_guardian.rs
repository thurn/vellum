// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Guardian {7}
//! Artifact Creature — Dragon, 4/4
//!
//! Flying
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 4d8ab34ce75b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusGuardian
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
