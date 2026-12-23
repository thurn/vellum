// Generated from the card store by `just card header`: notes go below the end marker.
//! Absolute Virtue {6}{W}{U}
//! Legendary Creature — Avatar Warrior, 8/8
//!
//! This spell can't be countered.
//! Flying
//! You have protection from each of your opponents. (You can't be dealt damage, enchanted, or
//! targeted by anything controlled by your opponents.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsoluteVirtue
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::PROTECTION_FROM_OPPONENTS),
            when: When::AsUsual,
        }),
    ])
    .card();
