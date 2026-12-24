// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Seeker {2}{B}{B}
//! Creature — Vampire Knight, 3/4
//!
//! Whenever a Vampire you control attacks, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread c6a368c76d99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SanctumSeeker
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
