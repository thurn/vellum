// Generated from the card store by `just card header`: notes go below the end marker.
//! Anafenza, Unyielding Lineage {2}{W}
//! Legendary Creature — Spirit Soldier, 2/2
//!
//! Flash
//! First strike
//! Whenever another nontoken creature you control dies, Anafenza endures 2. (Put two +1/+1 counters
//! on it or create a 2/2 white Spirit creature token.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};
use vellum_card::Subject;

static ANOTHER_NONTOKEN_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AnafenzaUnyieldingLineage
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLASH))
    .abilities(&[
        Ability::triggered(&ANOTHER_NONTOKEN_CREATURE_DIES).effect(&Effect::Keyword(&endure(
            this(),
            Amount::Fixed(2),
        ))),
    ])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
