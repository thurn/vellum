// Generated from the card store by `just card header`: notes go below the end marker.
//! Wistful Thinking {2}{U}
//! Sorcery
//!
//! Target player draws two cards, then discards four cards.
// End of the generated card header.
// Provisional (unread cfe68ca1928b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WistfulThinking
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            discard(target_player(), 4),
        ]))])
    .card();
