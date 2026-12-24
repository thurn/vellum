// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalry Drillmaster {1}{W}
//! Creature — Human Knight, 2/1
//!
//! When this creature enters, target creature gets +2/+0 and gains first strike until end of turn.
//! (It deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (unread 49f15205de75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalryDrillmaster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
