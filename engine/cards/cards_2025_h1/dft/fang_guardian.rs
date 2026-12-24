// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang Guardian {3}{G}
//! Creature — Ape Druid, 4/2
//!
//! Flash
//! When this creature enters, another target creature or Vehicle you control gets +2/+2 until end
//! of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangGuardian
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
                yours(),
            ]))
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
