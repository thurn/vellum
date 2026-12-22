// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Immobility {4}{W}
//! Enchantment Creature — Nightmare, 4/4
//!
//! When this creature enters, tap up to one target creature. If an opponent controls that creature,
//! put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one
//! from it instead.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfImmobility
    .abilities(&[when_enters(&sequence(&[
        Effect::Tap(target()),
        if_then(
            Condition::Is(target(), Filter::Whose(&Players::EachOpponent)),
            &add_counters(target(), CounterKind::Stun, 1),
        ),
    ]))
    .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
