// Generated from the card store by `just card header`: notes go below the end marker.
//! Flayer Drone {1}{B}{R}
//! Creature — Eldrazi Drone, 3/1
//!
//! Devoid (This card has no color.)
//! First strike
//! Whenever another colorless creature you control enters, target opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 093877b543ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colorless,
    ])),
);

pub static CARD: CardDef = Printed::FlayerDrone
    .keywords(Keywords::DEVOID.union(Keywords::FIRST_STRIKE))
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&lose_life(target_player(), 1))])
    .card();
