// Generated from the card store by `just card header`: notes go below the end marker.
//! Unburden {1}{B}{B}
//! Sorcery
//!
//! Target player discards two cards.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 1523d89546db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unburden
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
