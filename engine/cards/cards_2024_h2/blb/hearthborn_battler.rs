// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearthborn Battler {2}{R}
//! Creature — Lizard Warlock, 2/3
//!
//! Haste
//! Whenever a player casts their second spell each turn, this creature deals 2 damage to target
//! opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HearthbornBattler
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(
        &Trigger::casts(each_player(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .target(&TargetSpec::opponent())
    .effect(&deal_damage_to(target_player(), 2))])
    .card();
