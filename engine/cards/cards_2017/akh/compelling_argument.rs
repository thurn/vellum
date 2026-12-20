// Generated from the card store by `just card header`: notes go below the end marker.
//! Compelling Argument {1}{U}
//! Sorcery
//!
//! Target player mills five cards.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 66b7906cd251: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompellingArgument
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 5)),
        Ability::cycling(mana("{U}")),
    ])
    .card();
