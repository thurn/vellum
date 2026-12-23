// Generated from the card store by `just card header`: notes go below the end marker.
//! Giott, King of the Dwarves {R}{W}
//! Legendary Creature — Dwarf Noble, 1/1
//!
//! Double strike
//! Whenever Giott or another Dwarf you control enters and whenever an Equipment you control enters,
//! you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DWARF_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Dwarf), yours()])),
);
const EQUIPMENT_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
);

pub static CARD: CardDef = Printed::GiottKingOfTheDwarves
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&DWARF_ENTERS.also(&EQUIPMENT_ENTERS)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
