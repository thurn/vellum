// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Onslaught {2}{W}
//! Instant
//!
//! Up to two target creatures each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 25b057331c24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessOnslaught
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
