// Generated from the card store by `just card header`: notes go below the end marker.
//! Roil Cartographer {1}{U}
//! Creature — Merfolk Rogue, 1/3
//!
//! Landfall — Whenever a land you control enters, you get {E} (an energy counter).
//! {T}, Pay six {E}: Draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RoilCartographer
    .abilities(&[
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 6),
        ]))
        .effect(&draw(you(), 3)),
    ])
    .card();
