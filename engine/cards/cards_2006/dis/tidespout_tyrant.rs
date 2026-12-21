// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidespout Tyrant {5}{U}{U}{U}
//! Creature — Djinn, 5/5
//!
//! Flying
//! Whenever you cast a spell, return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft 61aa827b76c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidespoutTyrant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
