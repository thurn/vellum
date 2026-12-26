// Generated from the card store by `just card header`: notes go below the end marker.
//! Settle the Score {2}{B}{B}
//! Sorcery
//!
//! Exile target creature. Put two loyalty counters on a planeswalker you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SettleTheScore
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            choose(
                you(),
                permanents_controlled_by(&you(), Filter::Types(Types::PLANESWALKER)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            add_counters(those(), CounterKind::Loyalty, 2),
        ]))])
    .card();
