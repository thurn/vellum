// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperous Bandit {2}{R}
//! Creature — Raccoon Rogue, 2/2
//!
//! Offspring {1} (You may pay an additional {1} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! First strike
//! Whenever this creature deals combat damage to a player, create that many tapped Treasure tokens.
// End of the generated card header.
// Phase draft a38dcc579f57: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ProsperousBandit
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &TREASURE, Amount::Carried, Arrival::TAPPED),
        ),
    ])
    .casting(&[CastingOption::Offspring(mana("{1}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card()
    .creating(&[&TREASURE]);
