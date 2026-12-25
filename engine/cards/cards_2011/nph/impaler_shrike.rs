// Generated from the card store by `just card header`: notes go below the end marker.
//! Impaler Shrike {2}{U}{U}
//! Creature — Phyrexian Bird, 3/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, draw
//! three cards.
// End of the generated card header.
// Provisional (unread 478cb33346de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpalerShrike
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &draw(you(), 3)),
        ])),
    ])
    .card();
