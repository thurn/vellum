// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon of Loathing {5}{B}{B}
//! Creature — Demon, 7/7
//!
//! Flying, trample
//! Whenever this creature deals combat damage to a player, that player sacrifices a creature of
//! their choice.
// End of the generated card header.
// Phase draft eeb57f312324: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DemonOfLoathing
        .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
        .abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
                &sacrifice_chosen(that_player(), Filter::Types(Types::CREATURE), 1),
            ),
        ])
        .card();
