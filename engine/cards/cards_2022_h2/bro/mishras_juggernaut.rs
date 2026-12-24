// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Juggernaut {5}
//! Artifact Creature — Juggernaut, 5/3
//!
//! Trample
//! This creature attacks each combat if able.
//! Unearth {5}{R} ({5}{R}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 375eacb55eae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasJuggernaut
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::unearth(mana("{5}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
