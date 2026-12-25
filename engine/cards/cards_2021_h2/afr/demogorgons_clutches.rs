// Generated from the card store by `just card header`: notes go below the end marker.
//! Demogorgon's Clutches {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards, mills two cards, and loses 2 life. (To mill a card, a player
//! puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 6e176d82e303, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemogorgonsClutches
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::And])
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 2),
            mill(target_player(), 2),
            lose_life(target_player(), 2),
        ]))])
    .card();
