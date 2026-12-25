// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Caress {2}{B}
//! Sorcery
//!
//! Target player loses 1 life and you gain 1 life.
//! Draw a card.
// End of the generated card header.
// Provisional (unread eb873bd2a5ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastCaress
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 1),
            gain_life(you(), 1),
            draw(you(), 1),
        ]))])
    .card();
