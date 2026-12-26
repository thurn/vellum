// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumor Gatherer {1}{W}{W}
//! Creature — Elf Wizard, 2/1
//!
//! Alliance — Whenever another creature you control enters, scry 1. If this is the second time this
//! ability has resolved this turn, draw a card instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RumorGatherer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&if_else(
        Condition::Compare(
            Amount::TimesResolvedThisTurn,
            Comparison::Equal,
            Amount::Fixed(2),
        ),
        &draw(you(), 1),
        &scry(you(), 1),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
