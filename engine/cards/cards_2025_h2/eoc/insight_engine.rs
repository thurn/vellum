// Generated from the card store by `just card header`: notes go below the end marker.
//! Insight Engine {2}{U}
//! Artifact
//!
//! {2}, {T}: Put a charge counter on this artifact, then draw a card for each charge counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsightEngine
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            add_counters(this(), CounterKind::Charge, 1),
            Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Charge),
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();

