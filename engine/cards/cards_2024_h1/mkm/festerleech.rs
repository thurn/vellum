// Generated from the card store by `just card header`: notes go below the end marker.
//! Festerleech {B}
//! Creature — Zombie Leech, 1/1
//!
//! Whenever this creature deals combat damage to a player, you mill two cards.
//! {1}{B}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread ea7cbb10721f, rulings, ui): `just set debt` says what is left to settle.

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
