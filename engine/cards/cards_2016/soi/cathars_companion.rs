// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathar's Companion {2}{W}
//! Creature — Dog, 3/1
//!
//! Whenever you cast a noncreature spell, this creature gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft b7314df93855: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharsCompanion
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
