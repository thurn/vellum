// Generated from the card store by `just card header`: notes go below the end marker.
//! Insidious Bookworms {B}
//! Creature — Worm, 1/1
//!
//! When this creature dies, you may pay {1}{B}. If you do, target player discards a card at random.
// End of the generated card header.
// Provisional (unread 85799bcd4f0c, rulings, ui): `just set debt` says what is left to settle.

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
