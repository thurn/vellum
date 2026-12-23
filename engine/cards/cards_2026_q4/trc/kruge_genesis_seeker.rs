// Generated from the card store by `just card header`: notes go below the end marker.
//! Kruge, Genesis Seeker {2}{R}
//! Legendary Creature — Klingon Officer, 2/2
//!
//! Whenever Kruge attacks, attacking Klingons you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft b98ba2d3c3e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrugeGenesisSeeker
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Klingon),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
