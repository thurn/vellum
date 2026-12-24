// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of Hope {W}
//! Instant
//!
//! Choose one —
//! • You gain 4 life.
//! • Destroy target enchantment.
//! • Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread e6f3cdb16617, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightOfHope
    .abilities(&[Ability::modal(&Modal::choose_one(&[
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
    ]))])
    .card();
