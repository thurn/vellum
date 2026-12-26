// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm of Steel {3}{R}
//! Sorcery
//!
//! Storm of Steel deals 2 damage to each of one or two targets.
// End of the generated card header.
// Provisional (unread de2b67d08422, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormOfSteel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 2))
        .effect(&deal_damage_to_any_target(2))])
    .card();
