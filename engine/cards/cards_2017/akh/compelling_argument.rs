// Generated from the card store by `just card header`: notes go below the end marker.
//! Compelling Argument {1}{U}
//! Sorcery
//!
//! Target player mills five cards.
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 66b7906cd251, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompellingArgument
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 5)),
        Ability::cycling(mana("{U}")),
    ])
    .card();
