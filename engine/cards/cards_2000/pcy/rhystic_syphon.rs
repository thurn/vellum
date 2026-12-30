// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Syphon {3}{B}{B}
//! Sorcery
//!
//! Unless target player pays {3}, that player loses 5 life and you gain 5 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticSyphon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&unless_pays(
            &sequence(&[lose_life(target_player(), 5), gain_life(you(), 5)]),
            target_player(),
            mana("{3}"),
        ))])
    .card();
