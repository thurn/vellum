// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearts on Fire {1}{R}
//! Instant
//!
//! One or two target creatures each get +2/+1 until end of turn.
// End of the generated card header.
// Phase draft 3cb063bf7042: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartsOnFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
