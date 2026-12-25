// Generated from the card store by `just card header`: notes go below the end marker.
//! Healing Hands {2}{W}
//! Sorcery
//!
//! Target player gains 4 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 7a365c00bdac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealingHands
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[gain_life(target_player(), 4), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
