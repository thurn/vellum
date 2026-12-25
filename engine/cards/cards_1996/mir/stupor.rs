// Generated from the card store by `just card header`: notes go below the end marker.
//! Stupor {2}{B}
//! Sorcery
//!
//! Target opponent discards a card at random, then discards a card.
// End of the generated card header.
// Provisional (unread f49a6bbc441c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stupor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard_at_random(target_player(), Amount::Fixed(1)),
            discard(target_player(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
