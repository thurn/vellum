// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiosis {1}{G}
//! Instant
//!
//! Two target creatures each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 6f07ffa6704b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Symbiosis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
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
