// Generated from the card store by `just card header`: notes go below the end marker.
//! Play with Fire {R}
//! Instant
//!
//! Play with Fire deals 2 damage to any target. If a player is dealt damage this way, scry 1. (Look
//! at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlayWithFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            if_then(Condition::DealtDamageToPlayer, &scry(you(), 1)),
        ]))])
    .card();
