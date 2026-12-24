// Generated from the card store by `just card header`: notes go below the end marker.
//! Cutthroat Maneuver {3}{B}
//! Instant
//!
//! Up to two target creatures each get +1/+1 and gain lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 0ed1e67b01f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutthroatManeuver
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
