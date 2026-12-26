// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Yard Trainer {4}{R}
//! Creature — Human Knight, 3/3
//!
//! Trample, haste
//! When this creature enters, another target Knight you control gets +2/+2 and gains trample and
//! haste until end of turn.
// End of the generated card header.
// Provisional (unread 9d602a9f8b40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningYardTrainer
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Knight),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
