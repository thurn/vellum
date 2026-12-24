// Generated from the card store by `just card header`: notes go below the end marker.
//! Overflowing Insight {4}{U}{U}{U}
//! Sorcery
//!
//! Target player draws seven cards.
// End of the generated card header.
// Provisional (unread 0648a260d0a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverflowingInsight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 7))])
    .card();
