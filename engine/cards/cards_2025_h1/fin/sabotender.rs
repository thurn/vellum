// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabotender {1}{R}
//! Creature — Plant, 2/1
//!
//! Reach
//! Landfall — Whenever a land you control enters, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sabotender
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&deal_damage_to(each_opponent(), 1))])
    .card();
