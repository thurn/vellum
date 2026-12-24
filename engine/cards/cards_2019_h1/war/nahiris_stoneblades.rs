// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Stoneblades {1}{R}
//! Instant
//!
//! Up to two target creatures each get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread c6555e95abb8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NahirisStoneblades
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
