// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Turbine {5}
//! Artifact
//!
//! {T}: Create a 1/1 colorless Myr artifact creature token.
//! {T}, Tap five untapped Myr you control: Search your library for a Myr creature card, put it onto
//! the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Myr Turbine
use vellum_card::cost::{Chosen, Measure};
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::MyrTurbine
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &MYR, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Myr),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(5),
                },
            ),
        ]))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Myr),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&MYR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
