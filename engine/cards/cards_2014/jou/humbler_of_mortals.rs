// Generated from the card store by `just card header`: notes go below the end marker.
//! Humbler of Mortals {4}{G}{G}
//! Enchantment Creature — Elemental, 5/5
//!
//! Constellation — Whenever this creature or another enchantment you control enters, creatures you
//! control gain trample until end of turn.
// End of the generated card header.
// Provisional (unread e046f3d1c844, rulings, ui): `just set debt` says what is left to settle.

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
