// Generated from the card store by `just card header`: notes go below the end marker.
//! Faces of the Past {2}{U}
//! Enchantment
//!
//! Whenever a creature dies, tap all untapped creatures that share a creature type with it or untap
//! all tapped creatures that share a creature type with it.
// End of the generated card header.

use crate::prelude::*;

const UNTAPPED_KIN: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Tapped),
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
]));

const TAPPED_KIN: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Tapped,
    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
]));

pub static CARD: CardDef = Printed::FacesOfThePast
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Dies,
        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
    ))
    .effect(&one_of(&[Effect::Tap(UNTAPPED_KIN), Effect::Untap(TAPPED_KIN)]))])
    .card();
