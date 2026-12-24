// Generated from the card store by `just card header`: notes go below the end marker.
//! Snapping Creeper {2}{G}
//! Creature — Plant, 2/3
//!
//! Landfall — Whenever a land you control enters, this creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread b2ca020194b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SnappingCreeper
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::VIGILANCE)],
        Duration::EndOfTurn,
    ))])
    .card();
