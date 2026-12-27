// Generated from the card store by `just card header`: notes go below the end marker.
//! Guerrilla Tactics {1}{R}
//! Instant
//!
//! Guerrilla Tactics deals 2 damage to any target.
//! When a spell or ability an opponent controls causes you to discard this card, it deals 4 damage
//! to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuerrillaTactics
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
    ])
    .card();
