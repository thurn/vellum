// Generated from the card store by `just card header`: notes go below the end marker.
//! Ratadrabik of Urborg {2}{W}{B}
//! Legendary Creature — Zombie Wizard, 3/3
//!
//! Vigilance, ward {2}
//! Other Zombies you control have vigilance.
//! Whenever another legendary creature you control dies, create a token that's a copy of that
//! creature, except it's not legendary and it's a 2/2 black Zombie in addition to its other colors
//! and types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = Printed::RatadrabikOfUrborg
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::Another(Filter::All(&[
                creature(),
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&create_copy_except(
            you(),
            Objects::TriggeredOn,
            ExceptIx::new(0),
        )),
    ])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::PowerToughness(2, 2),
        CopyChange::AddColors(ColorWords::new(Colors::BLACK)),
        CopyChange::AddSubtype(Subtype::Zombie),
    ])])
    .card();
