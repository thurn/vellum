// Generated from the card store by `just card header`: notes go below the end marker.
//! Tributary Vaulter {2}{W}
//! Creature — Merfolk Warrior, 1/3
//!
//! Flying
//! Whenever this creature becomes tapped, another target Merfolk you control gets +2/+0 until end
//! of turn.
// End of the generated card header.
// Provisional (unread ac45d0800d8d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TributaryVaulter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
