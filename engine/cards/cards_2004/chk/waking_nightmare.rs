// Generated from the card store by `just card header`: notes go below the end marker.
//! Waking Nightmare {2}{B}
//! Sorcery — Arcane
//!
//! Target player discards two cards.
// End of the generated card header.
// Provisional (unread 9abdc88a1950, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakingNightmare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();
