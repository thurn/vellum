// Generated from the card store by `just card header`: notes go below the end marker.
//! Species Specialist {2}{B}{B}
//! Creature — Human Warrior, 2/3
//!
//! As this creature enters, choose a creature type.
//! Whenever a creature of the chosen type dies, you may draw a card.
// End of the generated card header.
// Provisional (unread 32a79b58d7e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::CreatureType),
    ])),
);

pub static CARD: CardDef = Printed::SpeciesSpecialist
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
