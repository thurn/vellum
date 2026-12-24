// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver, Speedster {3}{U}{R}
//! Legendary Creature — Mutant Hero, 3/4
//!
//! Flash
//! Double strike, haste
//! As long as Quicksilver is tapped, you may cast spells as though they had flash.
// End of the generated card header.
// Provisional (unread 29edef039c59, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverSpeedster
    .keywords(
        Keywords::DOUBLE_STRIKE
            .union(Keywords::FLASH)
            .union(Keywords::HASTE),
    )
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Any),
        when: When::AsInstant,
    })
    .only_if(&Condition::Is(this(), Filter::Tapped))])
    .card();
