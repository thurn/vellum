// Generated from the card store by `just card header`: notes go below the end marker.
//! Masked Gorgon {4}{B}
//! Creature — Gorgon, 5/5
//!
//! Green creatures and white creatures have protection from Gorgons.
//! Threshold — This creature has protection from green and from white as long as there are seven or
//! more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskedGorgon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::WHITE)]),
                Filter::Types(Types::CREATURE),
            ])),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Gorgon),
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
