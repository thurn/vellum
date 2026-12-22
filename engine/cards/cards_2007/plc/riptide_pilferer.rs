// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Pilferer {1}{U}
//! Creature — Merfolk Rogue, 1/1
//!
//! Whenever this creature deals combat damage to a player, that player discards a card.
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 8c5b8414ef6b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptidePilferer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
