// Generated from the card store by `just card header`: notes go below the end marker.
//! Nadier's Nightblade {2}{B}
//! Creature — Elf Warrior, 1/3
//!
//! Whenever a token you control leaves the battlefield, each opponent loses 1 life and you gain 1
//! life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
);

pub static CARD: CardDef = Printed::NadiersNightblade
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ]))])
    .card();
