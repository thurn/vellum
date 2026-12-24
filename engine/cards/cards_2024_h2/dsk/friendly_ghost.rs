// Generated from the card store by `just card header`: notes go below the end marker.
//! Friendly Ghost {3}{W}
//! Creature — Spirit, 2/4
//!
//! Flying
//! When this creature enters, target creature gets +2/+4 until end of turn.
// End of the generated card header.
// Provisional (unread e37495b97d7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FriendlyGhost
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
