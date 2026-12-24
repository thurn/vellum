// Generated from the card store by `just card header`: notes go below the end marker.
//! Anaba Ancestor {1}{R}
//! Creature — Minotaur Spirit, 1/1
//!
//! {T}: Another target Minotaur creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c698d7cdc998, rulings, ui): `just set debt` says what is left to settle.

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
