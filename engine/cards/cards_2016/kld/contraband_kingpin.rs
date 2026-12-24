// Generated from the card store by `just card header`: notes go below the end marker.
//! Contraband Kingpin {U}{B}
//! Creature — Aetherborn Rogue, 1/4
//!
//! Lifelink
//! Whenever an artifact you control enters, scry 1.
// End of the generated card header.
// Provisional (unread b81785259d25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ContrabandKingpin
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1))])
    .card();
