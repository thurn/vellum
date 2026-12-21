// Generated from the card store by `just card header`: notes go below the end marker.
//! Tandem Tactics {1}{W}
//! Instant
//!
//! Up to two target creatures each get +1/+2 until end of turn. You gain 2 life.
// End of the generated card header.
// Phase draft fcf24cef5a49: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TandemTactics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 2)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
