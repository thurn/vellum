// Generated from the card store by `just card header`: notes go below the end marker.
//! Razor Rings {1}{W}
//! Instant
//!
//! Razor Rings deals 4 damage to target attacking or blocking creature. You gain life equal to the
//! excess damage dealt this way.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorRings
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ])))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ExcessDamage(target()),
            },
        ]))])
    .card();
