// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man, Elusive Avenger {1}{U}{R}
//! Legendary Creature — Human Rogue Hero, 1/2
//!
//! Ant-Man can't be blocked by creatures with greater power.
//! Whenever Ant-Man deals combat damage to a player, create that many Treasure tokens.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::AntManElusiveAvenger
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::GreaterPower)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &TREASURE, Amount::Carried, Arrival::NONE),
        ),
    ])
    .card()
    .creating(&[&TREASURE]);
