// Generated from the card store by `just card header`: notes go below the end marker.
//! Airbender's Reversal {1}{W}
//! Instant — Lesson
//!
//! Choose one —
//! • Destroy target attacking creature.
//! • Airbend target creature you control. (Exile it. While it's exiled, its owner may cast it for
//! {2} rather than its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirbendersReversal
    .abilities(&[Ability::modal(&Modal::new(
        ModeCount::ONE,
        &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Attacking,
                ]))],
            ),
            Mode::new(
                &airbend(target()),
                &[TargetSpec::permanent(creature_you_control())],
            ),
        ],
    ))])
    .card();
