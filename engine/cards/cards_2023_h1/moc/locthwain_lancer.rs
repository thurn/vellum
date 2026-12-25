// Generated from the card store by `just card header`: notes go below the end marker.
//! Locthwain Lancer {4}{B}
//! Creature — Human Knight, 5/5
//!
//! Menace
//! Whenever a nontoken Knight you control dies, each opponent loses 1 life and you draw a card.
// End of the generated card header.
// Provisional (unread 6cbf31f8d10c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Knight),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LocthwainLancer
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&sequence(&[lose_life(each_opponent(), 1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
