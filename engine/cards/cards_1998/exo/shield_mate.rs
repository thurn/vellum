// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Mate {W}
//! Creature — Human Soldier, 1/1
//!
//! Sacrifice this creature: Target creature gets +0/+4 until end of turn.
// End of the generated card header.
// Provisional (unread a4b4719a8283, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldMate
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
