// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayward Servant {W}{B}
//! Creature — Zombie, 2/2
//!
//! Whenever another Zombie you control enters, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 6addf63d2fb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WaywardServant
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
