// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Falls {4}{U}
//! Creature — Merfolk Wizard, 2/5
//!
//! Whenever this creature or another non-Human creature you control enters, you may draw a card. If
//! you do, discard a card.
// End of the generated card header.
// Phase draft 867565b0d7eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Human)),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SageOfTheFalls
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .card();
