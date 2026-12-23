// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow of the Goblin {1}{R}
//! Enchantment
//!
//! Unreliable Visions — At the beginning of your first main phase, discard a card. If you do, draw
//! a card.
//! Undying Vengeance — Whenever you play a land or cast a spell from anywhere other than your hand,
//! this enchantment deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowOfTheGoblin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
        ),
        Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::OUTSIDE_HAND))
            .effect(&deal_damage_to(each_opponent(), 1)),
    ])
    .card();
