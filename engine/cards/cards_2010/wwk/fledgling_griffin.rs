// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Griffin {1}{W}
//! Creature — Griffin, 2/2
//!
//! Landfall — Whenever a land you control enters, this creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 0c79d2da0e3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FledglingGriffin
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
