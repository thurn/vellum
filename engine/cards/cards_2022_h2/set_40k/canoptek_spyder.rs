// Generated from the card store by `just card header`: notes go below the end marker.
//! Canoptek Spyder {5}
//! Artifact Creature — Spider, 4/4
//!
//! Flying
//! Fabricator Claw Array — Whenever another nontoken artifact creature or Vehicle you control
//! enters, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Not(&Filter::Token),
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::Subtype(Subtype::Vehicle),
        ]),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CanoptekSpyder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Fabricator Claw Array")])
    .card();
