// Generated from the card store by `just card header`: notes go below the end marker.
//! Triton Waverider {3}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Constellation — Whenever an enchantment you control enters, this creature gains flying until end
//! of turn.
// End of the generated card header.
// Provisional (unread e3e1676b34fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TritonWaverider
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
