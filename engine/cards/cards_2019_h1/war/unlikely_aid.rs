// Generated from the card store by `just card header`: notes go below the end marker.
//! Unlikely Aid {1}{B}
//! Instant
//!
//! Target creature gets +2/+0 and gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread ecebb72c33f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnlikelyAid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
