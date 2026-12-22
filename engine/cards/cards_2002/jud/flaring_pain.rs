// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaring Pain {1}{R}
//! Instant
//!
//! Damage can't be prevented this turn.
//! Flashback {R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft be6bf1a139ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlaringPain
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage,
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{R}"),
        parts: &[],
    }])
    .card();
