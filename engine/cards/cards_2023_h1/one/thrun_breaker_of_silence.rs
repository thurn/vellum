// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrun, Breaker of Silence {3}{G}{G}
//! Legendary Creature — Troll Shaman, 5/5
//!
//! This spell can't be countered.
//! Trample
//! Thrun can't be the target of nongreen spells your opponents control or abilities from nongreen
//! sources your opponents control.
//! During your turn, Thrun has indestructible.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrunBreakerOfSilence
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::UNTARGETABLE_BY_NONGREEN,
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
