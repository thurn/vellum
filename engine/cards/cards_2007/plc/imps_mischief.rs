// Generated from the card store by `just card header`: notes go below the end marker.
//! Imp's Mischief {1}{B}
//! Instant
//!
//! Change the target of target spell with a single target. You lose life equal to that spell's mana
//! value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpsMischief
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell().with_a_single_target())
        .effect(&sequence(&[
            Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .card();
