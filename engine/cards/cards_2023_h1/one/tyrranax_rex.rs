// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrranax Rex {4}{G}{G}{G}
//! Creature — Phyrexian Dinosaur, 8/8
//!
//! This spell can't be countered.
//! Trample, ward {4}, haste
//! Toxic 4 (Players dealt combat damage by this creature also get four poison counters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrranaxRex
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::toxic(4),
        Ability::ward(Cost::mana(mana("{4}"))),
    ])
    .card();
