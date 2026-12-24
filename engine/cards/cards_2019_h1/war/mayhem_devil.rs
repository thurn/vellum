// Generated from the card store by `just card header`: notes go below the end marker.
//! Mayhem Devil {1}{B}{R}
//! Creature — Devil, 3/3
//!
//! Whenever a player sacrifices a permanent, this creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread a227d4b7aac4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MayhemDevil
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
