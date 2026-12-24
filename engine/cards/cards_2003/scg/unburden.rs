// Generated from the card store by `just card header`: notes go below the end marker.
//! Unburden {1}{B}{B}
//! Sorcery
//!
//! Target player discards two cards.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 1523d89546db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unburden
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
