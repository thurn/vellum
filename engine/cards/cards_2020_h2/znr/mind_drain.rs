// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Drain {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards, mills a card, and loses 1 life. You gain 1 life. (To mill a
//! card, a player puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 808c5ce46bd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindDrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 2),
            mill(target_player(), 1),
            lose_life(target_player(), 1),
            gain_life(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And, Join::Stop])])
    .card();
