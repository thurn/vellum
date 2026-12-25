// Generated from the card store by `just card header`: notes go below the end marker.
//! Unhinge {2}{B}
//! Sorcery
//!
//! Target player discards a card.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 34b166bb6e86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unhinge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[discard(target_player(), 1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
