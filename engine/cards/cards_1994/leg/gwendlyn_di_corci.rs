// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwendlyn Di Corci {U}{B}{B}{R}
//! Legendary Creature — Human Rogue, 3/5
//!
//! {T}: Target player discards a card at random. Activate only during your turn.
// End of the generated card header.
// Phase draft 6104ea946cec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GwendlynDiCorci
    .abilities(&[Ability::activated(Cost::TAP)
        .during_your_turn()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
