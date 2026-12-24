// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare {2}{R}
//! Instant
//!
//! Flare deals 1 damage to any target.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread e7ec9b3e5c79, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flare
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[deal_damage_to_any_target(1), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
