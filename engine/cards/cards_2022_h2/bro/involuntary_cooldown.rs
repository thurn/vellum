// Generated from the card store by `just card header`: notes go below the end marker.
//! Involuntary Cooldown {3}{U}
//! Sorcery
//!
//! Tap up to two target artifacts and/or creatures. Put two stun counters on each of them. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvoluntaryCooldown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
