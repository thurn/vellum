// Generated from the card store by `just card header`: notes go below the end marker.
//! Interface Ace {1}{W}
//! Artifact Creature — Robot Pilot, 0/4
//!
//! This creature saddles Mounts and crews Vehicles using its toughness rather than its power.
//! Whenever this creature becomes tapped during your turn, untap it. This ability triggers only
//! once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::InterfaceAce
    .abilities(&[
        Ability::rule_change(&crews_with(Objects::This, CrewPower::Toughness)),
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .triggers_while(&Condition::TurnOf(Players::You))
            .triggers_once_each_turn()
            .effect(&Effect::Untap(this())),
    ])
    .card();
