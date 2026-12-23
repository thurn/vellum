// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Veteran {5}{G}
//! Creature — Centaur, 3/3
//!
//! Trample
//! {G}, Discard a card: Regenerate this creature.
// End of the generated card header.
// Phase draft 32b6498300b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurVeteran
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
    ])
    .card();
