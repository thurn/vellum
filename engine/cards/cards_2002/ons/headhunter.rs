// Generated from the card store by `just card header`: notes go below the end marker.
//! Headhunter {1}{B}
//! Creature — Human Cleric, 1/1
//!
//! Whenever this creature deals combat damage to a player, that player discards a card.
//! Morph {B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 1258fc750a6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Headhunter
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{B}")))])
    .card();
