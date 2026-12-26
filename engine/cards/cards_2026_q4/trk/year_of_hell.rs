// Generated from the card store by `just card header`: notes go below the end marker.
//! Year of Hell {1}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II, III — Each player draws a card. This Saga deals 2 damage to each player.
// End of the generated card header.
// Provisional (unread 79c21c1f1081, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YearOfHell
    .abilities(&[Ability::chapters::<1, 3>().effect(&sequence(&[
        draw(each_player(), 1),
        Effect::DealDamage {
            to: Recipients::Players(each_player()),
            amount: Amount::Fixed(2),
        },
    ]))])
    .card();
