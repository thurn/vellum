// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumi, Eclectic Earthbender {3}{G}{G}
//! Legendary Creature — Human Noble Ally, 4/4
//!
//! When Bumi enters, earthbend 1. (Target land you control becomes a 0/0 creature with haste that's
//! still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield
//! tapped.)
//! Whenever Bumi attacks, put two +1/+1 counters on each land creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BumiEclecticEarthbender
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(1))).target(&earthbend_target()),
        whenever_attacks(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
