// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Farmer {2}{B}
//! Creature — Human Peasant, 2/2
//!
//! Lifelink
//! When another creature you control dies, transform this creature.
//!
//! Depraved Harvester
//! Creature — Human Knight, 4/3
//!
//! Lifelink
// End of the generated card header.
// Provisional (unread b0847afccfa2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::DesperateFarmer,
    PrintedShape::DesperateFarmer,
    &[
        Printed::DesperateFarmer
            .keywords(Keywords::LIFELINK)
            .abilities(&[Ability::triggered(&TRIGGER_0).effect(&transform(this()))]),
        Printed::DepravedHarvester.keywords(Keywords::LIFELINK),
    ],
);
