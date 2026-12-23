// Generated from the card store by `just card header`: notes go below the end marker.
//! Linden, the Steadfast Queen {W}{W}{W}
//! Legendary Creature — Human Noble, 3/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Whenever a white creature you control attacks, you gain 1 life.
// End of the generated card header.
// Phase draft 4e40d8b7ddad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::WHITE),
    ])),
);

pub static CARD: CardDef = Printed::LindenTheSteadfastQueen
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
