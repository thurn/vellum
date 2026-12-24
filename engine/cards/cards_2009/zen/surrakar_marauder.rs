// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrakar Marauder {1}{B}
//! Creature — Surrakar, 2/1
//!
//! Landfall — Whenever a land you control enters, this creature gains intimidate until end of turn.
//! (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread ba08c225496b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SurrakarMarauder
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        Duration::EndOfTurn,
    ))])
    .card();
