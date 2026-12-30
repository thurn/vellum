// Generated from the card store by `just card header`: notes go below the end marker.
//! Heal {W}
//! Instant
//!
//! Prevent the next 1 damage that would be dealt to any target this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Heal
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[prevent_next_damage_to_any_target(1), delay(1)])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
