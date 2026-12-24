// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Feast {3}{B}{B}
//! Sorcery
//!
//! Target player loses 4 life and you gain 4 life.
// End of the generated card header.
// Provisional (unread 2951e6273cf3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 4),
            gain_life(you(), 4),
        ]))])
    .card();
