// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuttle Ace {4}{W}
//! Creature — Kelpien Pilot, 4/4
//!
//! During your turn, this creature has flying.
//! Whenever this creature becomes tapped, you gain 2 life.
// End of the generated card header.
// Provisional (unread 64474434c5a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuttleAce
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&gain_life(you(), 2)),
    ])
    .card();
