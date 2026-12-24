// Generated from the card store by `just card header`: notes go below the end marker.
//! Keening Banshee {2}{B}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! When this creature enters, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread d01f4a3ac062, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeningBanshee
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
