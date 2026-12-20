// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Welcome {W}
//! Enchantment
//!
//! Whenever a creature you control enters, you gain 1 life.
// End of the generated card header.
// Phase draft c4ecb10fccd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AjanisWelcome
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
