// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Stretch {8}{U}{U}
//! Sorcery
//!
//! Target player takes two extra turns after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeStretch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            extra_turn(target_player()),
            extra_turn(target_player()),
        ]))])
    .card();
