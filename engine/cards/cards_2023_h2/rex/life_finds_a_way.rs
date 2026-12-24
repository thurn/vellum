// Generated from the card store by `just card header`: notes go below the end marker.
//! Life Finds a Way {2}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control with power 4 or greater enters, populate. (Create a
//! token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (unread 7eb998487980, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::LifeFindsAWay
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&populate())])
    .card();
