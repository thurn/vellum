// Generated from the card store by `just card header`: notes go below the end marker.
//! Healing Hands {2}{W}
//! Sorcery
//!
//! Target player gains 4 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread d513d172ebc1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealingHands
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .target(&TargetSpec::player())
        .effect(&sequence(&[gain_life(target_player(), 4), draw(you(), 1)]))])
    .card();
