// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Might {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn.
//! Flashback {2}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 52fc71e11346: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
