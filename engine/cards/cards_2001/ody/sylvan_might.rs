// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Might {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn.
//! Flashback {2}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 52fc71e11346, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}{G}"),
        parts: &[],
    }])
    .card();
