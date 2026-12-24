// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostbite Pyromental {U}{R}{R}
//! Creature — Elemental, 4/4
//!
//! Trample, haste
//! Whenever this creature deals combat damage to a player, draw two cards.
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 4a77ec28212f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostbitePyromental
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
