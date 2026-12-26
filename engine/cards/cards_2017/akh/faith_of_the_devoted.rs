// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith of the Devoted {2}{B}
//! Enchantment
//!
//! Whenever you cycle or discard a card, you may pay {1}. If you do, each opponent loses 2 life and
//! you gain 2 life.
// End of the generated card header.
// Provisional (unread dc3005579047, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithOfTheDevoted
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
