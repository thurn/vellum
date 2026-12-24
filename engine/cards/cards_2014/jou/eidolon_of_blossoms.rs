// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Blossoms {2}{G}{G}
//! Enchantment Creature — Spirit, 2/2
//!
//! Constellation — Whenever this creature or another enchantment you control enters, draw a card.
// End of the generated card header.
// Phase draft eaddd4cccbf1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EidolonOfBlossoms
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
