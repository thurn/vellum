// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Stoneblades {1}{R}
//! Instant
//!
//! Up to two target creatures each get +2/+0 until end of turn.
// End of the generated card header.
// Phase draft c6555e95abb8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NahirisStoneblades
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
