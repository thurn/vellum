// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedship Broodtender {B}{G}
//! Creature — Insect Citizen, 2/3
//!
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! {3}{B}{G}, Sacrifice this creature: Return target creature or Spacecraft card from your
//! graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedshipBroodtender
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::activated(Cost::of(mana("{3}{B}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Spacecraft),
                ]),
                yours(),
            ])))
            .effect(&return_to_battlefield(target()))
            .as_a_sorcery(),
    ])
    .card();
