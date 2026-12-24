// Generated from the card store by `just card header`: notes go below the end marker.
//! Sick and Tired {2}{B}
//! Instant
//!
//! Two target creatures each get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread b2d9c257988d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SickAndTired
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
