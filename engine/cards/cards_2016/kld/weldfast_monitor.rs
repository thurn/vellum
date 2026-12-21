// Generated from the card store by `just card header`: notes go below the end marker.
//! Weldfast Monitor {3}
//! Artifact Creature — Lizard, 3/2
//!
//! {R}: This creature gains menace until end of turn.
// End of the generated card header.
// Phase draft e1eba2453262: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeldfastMonitor
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
