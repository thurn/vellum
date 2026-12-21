// Generated from the card store by `just card header`: notes go below the end marker.
//! Treefolk Seedlings {2}{G}
//! Creature — Treefolk, 2/*
//!
//! Treefolk Seedlings's toughness is equal to the number of Forests you control.
// End of the generated card header.
// Phase draft 7181fa6992cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreefolkSeedlings
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
