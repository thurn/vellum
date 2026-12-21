// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Sentinel {1}{R}
//! Creature — Eldrazi Drone, 1/4
//!
//! Devoid (This card has no color.)
//! Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft a400983946a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KozileksSentinel
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
