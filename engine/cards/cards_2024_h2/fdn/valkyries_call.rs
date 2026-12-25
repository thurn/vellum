// Generated from the card store by `just card header`: notes go below the end marker.
//! Valkyrie's Call {3}{W}{W}
//! Enchantment
//!
//! Whenever a nontoken, non-Angel creature you control dies, return that card to the battlefield
//! under its owner's control with a +1/+1 counter on it. It has flying and is an Angel in addition
//! to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        Filter::Not(&Filter::Subtype(Subtype::Angel)),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ValkyriesCall
    .abilities(&[
        Ability::triggered(&DIES).effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: None,
            counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
            changed: &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddSubtype(Subtype::Angel),
            ],
            tapped: false,
            linked: false,
            attacking: None,
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
