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
// Provisional (unread 375eacb55eae, rulings, ui): `just set debt` says what is left to settle.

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
