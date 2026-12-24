// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Skirmisher {1}{G}
//! Creature — Human Warrior, 2/1
//!
//! Constellation — Whenever an enchantment you control enters, this creature gets +1/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 5bd832f10d8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SetessanSkirmisher
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
