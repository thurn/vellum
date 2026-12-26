// Generated from the card store by `just card header`: notes go below the end marker.
//! Arm the Cathars {1}{W}{W}
//! Sorcery
//!
//! Until end of turn, target creature gets +3/+3, up to one other target creature gets +2/+2, and
//! up to one other target creature gets +1/+1. Those creatures gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmTheCathars
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(2),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                Objects::And(&Objects::And(&target(), &nth_target(1)), &nth_target(2)),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
