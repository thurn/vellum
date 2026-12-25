// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Cannonade {1}{R}{R}
//! Instant
//!
//! Orcish Cannonade deals 2 damage to any target and 3 damage to you.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e812d9f23ac3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishCannonade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            deal_damage_to(you(), 3),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
