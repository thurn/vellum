// Generated from the card store by `just card header`: notes go below the end marker.
//! Drainpipe Vermin {B}
//! Creature — Rat, 1/1
//!
//! When this creature dies, you may pay {B}. If you do, target player discards a card.
// End of the generated card header.
// Phase draft a84fdf653ae3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrainpipeVermin
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(if_you_do(), &discard(target_player(), 1)),
        ]))])
    .card();
