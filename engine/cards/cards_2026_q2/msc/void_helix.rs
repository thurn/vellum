// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Helix {4}{B}{B}
//! Instant
//!
//! Void Helix deals 5 damage to any target and you gain 5 life.
// End of the generated card header.
// Provisional (unread ea6dd2f1d4ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidHelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            gain_life(you(), 5),
        ]))])
    .card();
