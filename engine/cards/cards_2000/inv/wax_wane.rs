// Generated from the card store by `just card header`: notes go below the end marker.
//! Wax {G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//!
//! Wane {W}
//! Instant
//!
//! Destroy target enchantment.
// End of the generated card header.
// Phase draft 10d8b8b10413: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WaxWane,
    PrintedShape::Wax,
    &[
        Printed::Wax.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Wane.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target()))]),
    ],
);
