// Generated from the card store by `just card header`: notes go below the end marker.
//! Aliban's Tower {1}{R}
//! Instant
//!
//! Target blocking creature gets +3/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 3a960e10262e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlibansTower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
