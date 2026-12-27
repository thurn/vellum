// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruric Thar, the Unbowed {4}{R}{G}
//! Legendary Creature — Ogre Warrior, 6/6
//!
//! Reach, vigilance
//! Ruric Thar attacks each combat if able.
//! Whenever a player casts a noncreature spell, Ruric Thar deals 6 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuricTharTheUnbowed
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::EachPlayer, noncreature()))
            .effect(&deal_damage_to(that_player(), 6)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
