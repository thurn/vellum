// Generated from the card store by `just card header`: notes go below the end marker.
//! Winterflame {1}{U}{R}
//! Instant
//!
//! Choose one or both —
//! • Tap target creature.
//! • Winterflame deals 2 damage to target creature.
// End of the generated card header.
// Provisional (unread 2ae62c8217ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Winterflame
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .card();
