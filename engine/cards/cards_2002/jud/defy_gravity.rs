// Generated from the card store by `just card header`: notes go below the end marker.
//! Defy Gravity {U}
//! Instant
//!
//! Target creature gains flying until end of turn.
//! Flashback {U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft a3e21384595d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefyGravity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{U}"),
        parts: &[],
    }])
    .card();
