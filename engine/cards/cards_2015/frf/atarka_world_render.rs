// Generated from the card store by `just card header`: notes go below the end marker.
//! Atarka, World Render {5}{R}{G}
//! Legendary Creature — Dragon, 6/4
//!
//! Flying, trample
//! Whenever a Dragon you control attacks, it gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 90017b470795, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AtarkaWorldRender
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
