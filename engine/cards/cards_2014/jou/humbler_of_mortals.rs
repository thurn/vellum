// Generated from the card store by `just card header`: notes go below the end marker.
//! Humbler of Mortals {4}{G}{G}
//! Enchantment Creature — Elemental, 5/5
//!
//! Constellation — Whenever this creature or another enchantment you control enters, creatures you
//! control gain trample until end of turn.
// End of the generated card header.
// Phase draft e046f3d1c844: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HumblerOfMortals
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
