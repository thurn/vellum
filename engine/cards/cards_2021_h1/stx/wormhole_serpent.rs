// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormhole Serpent {4}{U}
//! Creature — Serpent, 3/5
//!
//! {3}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft c2ef9da6ba04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormholeSerpent
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}")))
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
