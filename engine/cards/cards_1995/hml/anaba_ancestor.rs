// Generated from the card store by `just card header`: notes go below the end marker.
//! Anaba Ancestor {1}{R}
//! Creature — Minotaur Spirit, 1/1
//!
//! {T}: Another target Minotaur creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft c698d7cdc998: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnabaAncestor
    .abilities(&[Ability::activated(Cost::TAP)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Minotaur),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
