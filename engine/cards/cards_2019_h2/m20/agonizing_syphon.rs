// Generated from the card store by `just card header`: notes go below the end marker.
//! Agonizing Syphon {3}{B}
//! Sorcery
//!
//! Agonizing Syphon deals 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Provisional (unread 286fc42272fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgonizingSyphon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .card();
