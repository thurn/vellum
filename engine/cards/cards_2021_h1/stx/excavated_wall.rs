// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavated Wall {1}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {1}, {T}: Mill a card. (Put the top card of your library into your graveyard.)
// End of the generated card header.
// Phase draft a1526d399390: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExcavatedWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&mill(you(), 1))
    ])
    .card();
