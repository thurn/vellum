// Generated from the card store by `just card header`: notes go below the end marker.
//! Nexus Wardens {2}{G}
//! Creature — Satyr Archer, 1/4
//!
//! Reach
//! Constellation — Whenever an enchantment you control enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread 3f4865fabe40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NexusWardens
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
