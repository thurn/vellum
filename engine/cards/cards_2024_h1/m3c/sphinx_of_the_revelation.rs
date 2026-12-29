// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of the Revelation {3}{W}{U}
//! Artifact Creature — Sphinx, 4/5
//!
//! Flying, lifelink
//! Whenever you gain life, you get that many {E} (energy counters).
//! {W}{U}{U}, {T}, Pay X {E}: Draw X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfTheRevelation
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::AddPlayerCounters {
            player: you(),
            kind: CounterKind::Energy,
            count: Amount::Carried,
        }),
        Ability::activated(Cost::of(
            mana("{W}{U}{U}"),
            &[
                CostPart::TAP,
                CostPart::PayCountersX(CounterKind::Energy),
            ],
        ))
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::X,
        }),
    ])
    .card();
