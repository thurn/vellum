// Generated from the card store by `just card header`: notes go below the end marker.
//! Obyra, Dreaming Duelist {U}{B}
//! Legendary Creature — Faerie Warrior, 2/2
//!
//! Flash
//! Flying
//! Whenever another Faerie you control enters, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread d4bad75fda87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Faerie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ObyraDreamingDuelist
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1))])
    .card();
