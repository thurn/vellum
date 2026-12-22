// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Claws {G}
//! Instant
//!
//! Target creature loses flying until end of turn.
//! Flashback {G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 589ba0dcd73f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyClaws
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{G}"),
        parts: &[],
    }])
    .card();
