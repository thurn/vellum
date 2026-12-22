// Generated from the card store by `just card header`: notes go below the end marker.
//! Festerleech {B}
//! Creature — Zombie Leech, 1/1
//!
//! Whenever this creature deals combat damage to a player, you mill two cards.
//! {1}{B}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft ea7cbb10721f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Festerleech
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&mill(you(), 2)),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
