// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrosiphon {U}{U}{R}
//! Instant
//!
//! Counter target spell. You get an amount of {E} (energy counters) equal to its mana value.
// End of the generated card header.
// Provisional (unread 3d81fdd65153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Electrosiphon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::ManaValue(target()),
            },
        ]))])
    .card();
