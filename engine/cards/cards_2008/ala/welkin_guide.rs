// Generated from the card store by `just card header`: notes go below the end marker.
//! Welkin Guide {4}{W}
//! Creature — Bird Cleric, 2/2
//!
//! Flying
//! When this creature enters, target creature gets +2/+2 and gains flying until end of turn.
// End of the generated card header.
// Provisional (unread edaeb040f5f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WelkinGuide
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
