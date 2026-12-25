// Generated from the card store by `just card header`: notes go below the end marker.
//! Shackle Slinger {2}{U}
//! Creature — Human Soldier, 3/2
//!
//! Whenever you cast your second spell each turn, choose target creature an opponent controls. If
//! it's tapped, put a stun counter on it. Otherwise, tap it. (If a permanent with a stun counter
//! would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShackleSlinger
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        Filter::Whose(&Players::EachOpponent),
    ])))
    .effect(&if_else(
        Condition::Is(target(), Filter::Tapped),
        &add_counters(target(), CounterKind::Stun, 1),
        &Effect::Tap(target()),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
