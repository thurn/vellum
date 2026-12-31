// Generated from the card store by `just card header`: notes go below the end marker.
//! Ransack {3}{U}
//! Sorcery
//!
//! Look at the top five cards of target player's library. Put any number of them on the bottom of
//! that library in any order and the rest on top of the library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ransack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Fateseal {
            player: you(),
            library: target_player(),
            count: Amount::Fixed(5),
        })])
    .card();
