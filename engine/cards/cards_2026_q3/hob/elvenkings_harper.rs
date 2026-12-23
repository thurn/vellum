// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvenking's Harper {1}{U}
//! Creature — Elf Bard, 2/2
//!
//! {4}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft b047a06fb944: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenkingsHarper
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{U}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
