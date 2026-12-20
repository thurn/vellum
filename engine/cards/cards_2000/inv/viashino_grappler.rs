// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Grappler {2}{R}
//! Creature — Lizard, 3/1
//!
//! {G}: This creature gains trample until end of turn.
// End of the generated card header.
// Phase draft fe35bc65bfc0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoGrappler
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
