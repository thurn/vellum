// Generated from the card store by `just card header`: notes go below the end marker.
//! Sovereign's Bite {1}{B}
//! Sorcery
//!
//! Target player loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (unread c060a1767763, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SovereignsBite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
        ]))])
    .card();
