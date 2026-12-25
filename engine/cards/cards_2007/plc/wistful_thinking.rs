// Generated from the card store by `just card header`: notes go below the end marker.
//! Wistful Thinking {2}{U}
//! Sorcery
//!
//! Target player draws two cards, then discards four cards.
// End of the generated card header.
// Provisional (unread 6ec6254e81f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WistfulThinking
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            discard(target_player(), 4),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
