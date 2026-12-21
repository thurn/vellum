// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Docent {1}{W}
//! Creature — Spirit Chimera, 3/1
//!
//! {W}, Exile this card from your graveyard: You gain 2 life. Surveil 1. Activate only as a
//! sorcery. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft 93e26cf4c150: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneDocent
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&sequence(&[gain_life(you(), 2), surveil(you(), 1)])),
    ])
    .card();
