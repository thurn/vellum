// Generated from the card store by `just card header`: notes go below the end marker.
//! Grind {1}{B}
//! Sorcery
//!
//! Put a -1/-1 counter on each of up to two target creatures.
//!
//! Dust {3}{W}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Exile any number of target creatures that have -1/-1 counters on them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GrindDust,
    PrintedShape::Grind,
    &[
        Printed::Grind.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 1))]),
        Printed::Dust
            .abilities(&[Ability::spell()
                .target(&TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::All(&[creature(), Filter::WithCounter(Some(CounterKind::MinusOne))]),
                ))
                .effect(&exile(target()))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
