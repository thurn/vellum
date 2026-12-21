// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Scourer {1}{B}
//! Creature — Eldrazi Drone, 1/2
//!
//! Devoid (This card has no color.)
//! Flying
//! Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft ae24af7ce932: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyScourer
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
