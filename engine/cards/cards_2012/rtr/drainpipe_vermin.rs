// Generated from the card store by `just card header`: notes go below the end marker.
//! Drainpipe Vermin {B}
//! Creature — Rat, 1/1
//!
//! When this creature dies, you may pay {B}. If you do, target player discards a card.
// End of the generated card header.
// Provisional (unread a84fdf653ae3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrainpipeVermin
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(if_you_do(), &discard(target_player(), 1)),
        ]))])
    .card();
