// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Hunger {2}{G}
//! Instant
//!
//! Target creature gets +3/+1 and gains trample until end of turn.
//! Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 66231e2eaea0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildHunger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
