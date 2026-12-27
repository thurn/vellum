// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord Dromoka {4}{G}{W}
//! Legendary Creature — Elder Dragon, 5/7
//!
//! This spell can't be countered.
//! Flying, lifelink
//! Your opponents can't cast spells during your turn.
// End of the generated card header.
// Provisional (unread 52c38458510c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonlordDromoka
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        })
        .only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
