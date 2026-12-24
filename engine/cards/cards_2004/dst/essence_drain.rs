// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Drain {4}{B}
//! Sorcery
//!
//! Essence Drain deals 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Provisional (unread 8232e60711a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceDrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .card();
