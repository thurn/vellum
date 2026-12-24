// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Blizzard-Herder {1}{R}
//! Creature — Goblin Shaman, 1/1
//!
//! When this creature dies, each player sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread 2aac31021303, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiBlizzardHerder
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::LAND),
            1,
        ))],
    )
    .card();
