// Generated from the card store by `just card header`: notes go below the end marker.
//! Anafenza, Kin-Tree Spirit {W}{W}
//! Legendary Creature — Spirit Soldier, 2/2
//!
//! Whenever another nontoken creature you control enters, bolster 1. (Choose a creature with the
//! least toughness among creatures you control and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread b1de1b574c78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AnafenzaKinTreeSpirit
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&bolster(1))])
    .card();
