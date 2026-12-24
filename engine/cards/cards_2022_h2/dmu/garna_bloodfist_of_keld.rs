// Generated from the card store by `just card header`: notes go below the end marker.
//! Garna, Bloodfist of Keld {1}{B}{R}{R}
//! Legendary Creature — Human Berserker, 4/3
//!
//! Whenever another creature you control dies, draw a card if it was attacking. Otherwise, Garna
//! deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WAS_ATTACKING: Condition = Condition::Is(Objects::TriggeredOn, Filter::Attacking);

pub static CARD: CardDef = Printed::GarnaBloodfistOfKeld
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::Another(Filter::All(&[creature(), yours()])),
    ))
    .effect(&if_else(
        WAS_ATTACKING,
        &draw(you(), 1),
        &deal_damage_to(each_opponent(), 1),
    ))])
    .card();
