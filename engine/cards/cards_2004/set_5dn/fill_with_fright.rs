// Generated from the card store by `just card header`: notes go below the end marker.
//! Fill with Fright {3}{B}
//! Sorcery
//!
//! Target player discards two cards. Scry 2. (Look at the top two cards of your library, then put
//! any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread e49efef84f4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FillWithFright
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[discard(target_player(), 2), scry(you(), 2)]))])
    .card();
