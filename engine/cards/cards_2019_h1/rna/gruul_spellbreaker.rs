// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Spellbreaker {1}{R}{G}
//! Creature — Ogre Warrior, 3/3
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Trample
//! During your turn, you and this creature have hexproof.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_TURN: Condition = Condition::TurnOf(Players::You);

pub static CARD: CardDef = Printed::GruulSpellbreaker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::riot(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        })
        .only_if(&YOUR_TURN),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();
