// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Rats {1}{B}
//! Creature — Zombie Rat, 1/1
//!
//! When this creature enters, each player discards a card.
//! Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 41c8c61e2a85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottingRats
    .abilities(&[
        when_enters(&discard(each_player(), 1)),
        Ability::unearth(mana("{1}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
