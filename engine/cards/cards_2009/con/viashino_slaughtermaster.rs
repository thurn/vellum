// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Slaughtermaster {1}{R}
//! Creature — Lizard Warrior, 1/1
//!
//! Double strike
//! {B}{G}: This creature gets +1/+1 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 615a48a31353, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoSlaughtermaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
