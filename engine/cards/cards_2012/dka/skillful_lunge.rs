// Generated from the card store by `just card header`: notes go below the end marker.
//! Skillful Lunge {1}{W}
//! Instant
//!
//! Target creature gets +2/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 2ee5485d78ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkillfulLunge
    .abilities(&[Ability::spell()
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
