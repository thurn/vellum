// Generated from the card store by `just card header`: notes go below the end marker.
//! Hystrodon {4}{G}
//! Creature — Beast, 3/4
//!
//! Trample
//! Whenever this creature deals combat damage to a player, you may draw a card.
//! Morph {1}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft eac1ca7f2475: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hystrodon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{G}{G}")))])
    .card();
