// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodi Lich {3}{B}{B}
//! Creature — Zombie Cleric, 4/2
//!
//! When this creature enters, you become the monarch.
//! Whenever you become the monarch, target player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CustodiLich
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::takes(PlayerDesignation::Monarch, Players::You))
            .target(&TargetSpec::player())
            .effect(&sacrifice_chosen(target_player(), creature(), 1)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
