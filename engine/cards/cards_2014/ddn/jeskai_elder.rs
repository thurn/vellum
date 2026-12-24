// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Elder {1}{U}
//! Creature — Human Monk, 1/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard
//! a card.
// End of the generated card header.
// Provisional (unread 5acbe7f65183, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiElder
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();
