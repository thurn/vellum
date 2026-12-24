// Generated from the card store by `just card header`: notes go below the end marker.
//! Deception {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards.
// End of the generated card header.
// Provisional (unread 503e347526e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deception
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 2))])
    .card();
