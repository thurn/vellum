// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearts on Fire {1}{R}
//! Instant
//!
//! One or two target creatures each get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 3cb063bf7042, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartsOnFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
