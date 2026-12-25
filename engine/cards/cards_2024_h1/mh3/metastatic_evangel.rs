// Generated from the card store by `just card header`: notes go below the end marker.
//! Metastatic Evangel {1}{W}
//! Creature — Phyrexian Human Cleric, 3/1
//!
//! Whenever another nontoken creature you control enters, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MetastaticEvangel
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::Proliferate)])
    .card();
