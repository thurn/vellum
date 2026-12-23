// Generated from the card store by `just card header`: notes go below the end marker.
//! Plated Onslaught {3}{W}{W}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Creatures you control get +2/+1 until end of turn.
// End of the generated card header.
// Phase draft 6dd8b5445a5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlatedOnslaught
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
