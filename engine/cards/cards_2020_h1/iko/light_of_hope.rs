// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of Hope {W}
//! Instant
//!
//! Choose one —
//! • You gain 4 life.
//! • Destroy target enchantment.
//! • Put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft c2ba9aacd0ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightOfHope
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&gain_life(you(), 4), &[]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
        ],
        spree: false,
    })])
    .card();
