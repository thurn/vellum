// Generated from the card store by `just card header`: notes go below the end marker.
//! Flay Essence {1}{B}{B}
//! Sorcery
//!
//! Exile target creature or planeswalker. You gain life equal to the number of counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlayEssence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ])))
        .effect(&sequence(&[
            exile(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::AllCounters(&target()),
            },
        ]))])
    .card();
