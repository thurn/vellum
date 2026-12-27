// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrun, the Last Troll {2}{G}{G}
//! Legendary Creature — Troll Shaman, 4/4
//!
//! This spell can't be countered.
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! {1}{G}: Regenerate Thrun.
// End of the generated card header.
// Provisional (unread 3267fb4ab90a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrunTheLastTroll
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this())),
    ])
    .card();
