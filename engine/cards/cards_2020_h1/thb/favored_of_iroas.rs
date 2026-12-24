// Generated from the card store by `just card header`: notes go below the end marker.
//! Favored of Iroas {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Constellation — Whenever an enchantment you control enters, this creature gains double strike
//! until end of turn. (It deals both first-strike and regular combat damage.)
// End of the generated card header.
// Phase draft 4cfcb58f8018: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FavoredOfIroas
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
