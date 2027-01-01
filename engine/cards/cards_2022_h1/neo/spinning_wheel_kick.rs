// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinning Wheel Kick {X}{X}{G}{G}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to each of X target creatures and/or
//! planeswalkers.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinningWheelKick
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            ),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        }))])
    .card();
