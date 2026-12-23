// Generated from the card store by `just card header`: notes go below the end marker.
//! Atmospheric Greenhouse {4}{G}
//! Artifact — Spacecraft, 5/4
//!
//! When this Spacecraft enters, put a +1/+1 counter on each creature you control.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 8+ | Flying, trample
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtmosphericGreenhouse
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
        ])),
    ])
    .card();
