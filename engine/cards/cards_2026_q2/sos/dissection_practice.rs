// Generated from the card store by `just card header`: notes go below the end marker.
//! Dissection Practice {B}
//! Instant
//!
//! Target opponent loses 1 life and you gain 1 life.
//! Up to one target creature gets +1/+1 until end of turn.
//! Up to one target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 94b8f7582421, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DissectionPractice
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(2),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
