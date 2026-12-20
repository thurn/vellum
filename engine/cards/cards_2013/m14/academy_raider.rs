// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Raider {2}{R}
//! Creature — Human Warrior, 1/1
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Whenever this creature deals combat damage to a player, you may discard a card. If you do, draw
//! a card.
// End of the generated card header.
// Phase draft aa9e4863a37b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyRaider
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
