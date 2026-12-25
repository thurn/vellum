// Generated from the card store by `just card header`: notes go below the end marker.
//! Hopeless Nightmare {B}
//! Enchantment
//!
//! When this enchantment enters, each opponent discards a card and loses 2 life.
//! When this enchantment is put into a graveyard from the battlefield, scry 2.
//! {2}{B}: Sacrifice this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HopelessNightmare
    .abilities(&[
        when_enters(&sequence(&[
            discard(each_opponent(), 1),
            lose_life(each_opponent(), 2),
        ])),
        Ability::triggered(&Trigger::DIES).effect(&scry(you(), 2)),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&sacrifice(this())),
    ])
    .card();
