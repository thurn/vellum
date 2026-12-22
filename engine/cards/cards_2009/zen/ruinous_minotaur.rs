// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Minotaur {1}{R}{R}
//! Creature — Minotaur Warrior, 5/2
//!
//! Whenever this creature deals damage to an opponent, sacrifice a land.
// End of the generated card header.
// Phase draft 61d88b7c0ce7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousMinotaur
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&sacrifice_chosen(you(), Filter::Types(Types::LAND), 1))])
    .card();
