// Generated from the card store by `just card header`: notes go below the end marker.
//! Averna, the Chaos Bloom {G}{U}{R}
//! Legendary Creature — Elemental Shaman, 4/2
//!
//! As you cascade, you may put a land card from among the exiled cards onto the battlefield tapped.
//! (Do this after the last card is exiled but before deciding whether to cast a nonland card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvernaTheChaosBloom
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::LandDuringCascade,
        when: When::AsUsual,
    })])
    .card();
