// Generated from the card store by `just card header`: notes go below the end marker.
//! Gearseeker Serpent {5}{U}{U}
//! Creature — Serpent, 5/6
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! {5}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 2f3f09c4fc03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GearseekerSerpent
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::activated(Cost::mana(mana("{5}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
