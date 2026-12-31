// Generated from the card store by `just card header`: notes go below the end marker.
//! Coming Attraction {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Open an Attraction. (Put the top card of your Attraction deck onto the battlefield.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComingAttraction
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        open_attractions(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::AttractionPrint;

    const BOOTH: &str = Card::InformationBooth;
    const PRINT: AttractionPrint = AttractionPrint(49);
    const COMING: &str = Card::ComingAttraction;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Coming Attraction opens an Attraction when there is no basic land to find")
            .interaction(&[BOOTH])
            .attractions(P0, &[PRINT])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[COMING])
            .library(P0, &[Card::Ornithopter])
            .actions(&[ME.casts(COMING), Resolve, ME.controls(BOOTH, 1)]),
    ];
}
