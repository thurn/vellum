// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Elder {1}{U}
//! Creature — Human Monk, 1/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard
//! a card.
// End of the generated card header.
// Phase draft 5acbe7f65183: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
