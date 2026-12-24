// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Guardian {2}{B}
//! Enchantment Creature — Zombie, 1/4
//!
//! Constellation — Whenever this creature or another enchantment you control enters, each opponent
//! loses 1 life.
// End of the generated card header.
// Phase draft 9adedefce631: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GrimGuardian
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
