// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunstar Lightsmith {3}{W}
//! Creature — Human Artificer, 3/3
//!
//! Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunstarLightsmith
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
