// Generated from the card store by `just card header`: notes go below the end marker.
//! Insidious Bookworms {B}
//! Creature — Worm, 1/1
//!
//! When this creature dies, you may pay {1}{B}. If you do, target player discards a card at random.
// End of the generated card header.
// Phase draft 85799bcd4f0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsidiousBookworms
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{B}")),
            if_then(
                if_you_do(),
                &discard_at_random(target_player(), Amount::Fixed(1)),
            ),
        ]))])
    .card();
