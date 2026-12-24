// Generated from the card store by `just card header`: notes go below the end marker.
//! Skorpekh Destroyer {2}{B}{B}
//! Artifact Creature — Necron, 4/2
//!
//! Deathtouch
//! Hyperphase Threshers — Whenever an artifact you control enters, this creature gains first strike
//! until end of turn.
// End of the generated card header.
// Provisional (unread 250d6ca6c1a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SkorpekhDestroyer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Hyperphase Threshers")])
    .card();
