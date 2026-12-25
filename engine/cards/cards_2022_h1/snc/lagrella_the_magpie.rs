// Generated from the card store by `just card header`: notes go below the end marker.
//! Lagrella, the Magpie {G}{W}{U}
//! Legendary Creature — Human Soldier, 2/3
//!
//! When Lagrella enters, exile any number of other target creatures controlled by different players
//! until Lagrella leaves the battlefield. When an exiled card enters under your control this way,
//! put two +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LagrellaTheMagpie
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(u8::MAX, TargetKind::Permanent, creature())
                    .other()
                    .different(Quality::Controller),
            )
            .effect(&sequence(&[
                exile_until_this_leaves(target()),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::returned_by_this(Players::You)).effect(&add_counters(
            carried_object(),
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
