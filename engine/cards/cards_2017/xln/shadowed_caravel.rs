// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowed Caravel {2}
//! Artifact — Vehicle, 2/2
//!
//! Whenever a creature you control explores, put a +1/+1 counter on this Vehicle.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowedCaravel
    .abilities(&[
        Ability::triggered(&Trigger::explores(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::crew(2),
    ])
    .card();
