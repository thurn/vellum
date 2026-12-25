// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathe Your Last {1}{B}{B}
//! Instant
//!
//! Destroy target creature or planeswalker. You gain 1 life for each of its colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The life is gained before the destroy instruction, so that the colors are read while the
/// permanent is still on the battlefield. Nothing can happen between the two instructions.
pub static CARD: CardDef = Printed::BreatheYourLast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::ColorsOf(target()),
            },
            destroy(target()),
        ]))])
    .card();
