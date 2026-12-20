// Generated from the card store by `just card header`: notes go below the end marker.
//! Augmenting Automaton {1}
//! Artifact Creature — Construct, 1/1
//!
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft d52ec038b4ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AugmentingAutomaton
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
