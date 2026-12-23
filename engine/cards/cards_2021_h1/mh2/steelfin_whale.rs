// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelfin Whale {5}{U}
//! Creature — Whale, 3/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Whenever an artifact you control enters, untap this creature.
// End of the generated card header.
// Phase draft ef8348d4e0eb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SteelfinWhale
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::triggered(&TRIGGER_0).effect(&Effect::Untap(this())),
    ])
    .card();
