// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Spike {1}{U}
//! Instant
//!
//! Choose target spell. You get {E}{E} (two energy counters), then you may pay any amount of {E}.
//! Counter that spell unless its controller pays {1} for each {E} paid this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 2),
            may_pay_any_counters(Players::You, CounterKind::Energy),
            unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::ThatMany)),
            ),
        ]))])
    .card();
