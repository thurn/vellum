// Generated from the card store by `just card header`: notes go below the end marker.
//! Zilortha, Strength Incarnate {3}{R}{G}
//! Legendary Creature — Dinosaur, 7/3
//!
//! Trample
//! Lethal damage dealt to creatures you control is determined by their power rather than their
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZilorthaStrengthIncarnate
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: permanents(creature_you_control()),
            rule: PermanentRule::LethalDamageByPower,
        },
        when: When::AsUsual,
    })])
    .card();
