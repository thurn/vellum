// Generated from the card store by `just card header`: notes go below the end marker.
//! Glasses of Urza {1}
//! Artifact
//!
//! {T}: Look at target player's hand.
// End of the generated card header.
// Provisional (unread b9ca4a260942, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlassesOfUrza
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .card();
