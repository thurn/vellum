// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Specter {4}{B}{B}
//! Creature — Specter, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player discards two cards.
//! Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 24f06333ec9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 2)),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}{B}")))])
    .card();
