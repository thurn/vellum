// Generated from the card store by `just card header`: notes go below the end marker.
//! Gonti's Aether Heart {6}
//! Legendary Artifact
//!
//! Whenever Gonti's Aether Heart or another artifact you control enters, you get {E}{E} (two energy
//! counters).
//! Pay eight {E}, Exile Gonti's Aether Heart: Take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GontisAetherHeart
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::PayCounters(CounterKind::Energy, 8),
            CostPart::This(CostAction::Exile),
        ]))
        .effect(&extra_turn(you())),
    ])
    .card();
