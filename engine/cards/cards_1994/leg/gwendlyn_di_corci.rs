// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwendlyn Di Corci {U}{B}{B}{R}
//! Legendary Creature — Human Rogue, 3/5
//!
//! {T}: Target player discards a card at random. Activate only during your turn.
// End of the generated card header.
// Provisional (unread 6104ea946cec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GwendlynDiCorci
    .abilities(&[Ability::activated(Cost::TAP)
        .during_your_turn()
        .target(&TargetSpec::player())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
