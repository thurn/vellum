// Generated from the card store by `just card header`: notes go below the end marker.
//! Press the Advantage {2}{G}{G}
//! Instant
//!
//! Up to two target creatures each get +2/+2 and gain trample until end of turn.
// End of the generated card header.
// Provisional (unread 3e6895d23142, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PressTheAdvantage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
