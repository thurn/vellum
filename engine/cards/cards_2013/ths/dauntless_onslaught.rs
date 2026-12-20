// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Onslaught {2}{W}
//! Instant
//!
//! Up to two target creatures each get +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 25b057331c24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessOnslaught
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
