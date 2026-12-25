// Generated from the card store by `just card header`: notes go below the end marker.
//! Invert Polarity {U}{U}{R}
//! Instant
//!
//! Choose target spell, then flip a coin. If you win the flip, gain control of that spell and you
//! may choose new targets for it. If you lose the flip, counter that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAKE: Effect = sequence(&[
    Effect::OnStack(StackEffect::GainControl { of: target() }),
    Effect::OnStack(StackEffect::ChangeTargets {
        of: target(),
        how: TargetChange::ChooseNew,
    }),
]);

pub static CARD: CardDef = Printed::InvertPolarity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            flip_coin(you()),
            if_else(if_you_win_the_flip(), &TAKE, &counter(target())),
        ]))])
    .card();
