// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko's Offense {R}
//! Sorcery
//!
//! Zuko's Offense deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread b2ae903e3179, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZukosOffense
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
