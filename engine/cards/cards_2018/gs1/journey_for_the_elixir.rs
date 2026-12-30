// Generated from the card store by `just card header`: notes go below the end marker.
//! Journey for the Elixir {2}{G}
//! Sorcery
//!
//! Search your library and graveyard for a basic land card and a card named Jiang Yanggu, reveal
//! them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JourneyForTheElixir
    .abilities(&[Ability::spell().effect(&Effect::SearchZones {
        searcher: Players::You,
        owner: &Players::You,
        zones: &[Zone::Library, Zone::Graveyard],
        filter: Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Filter::Named("Jiang Yanggu"),
        ]),
        count: Amount::Fixed(2),
        found: Found::OneOfEach(PutTo::Hand { reveal: true }),
        either: false,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOURNEY: &str = Card::JourneyForTheElixir;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A basic land card in the graveyard must be found")
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .hand(P0, &[JOURNEY])
                .graveyard(P0, &[Card::Island])
                .library(P0, &[Card::JiangYanggu, Prop::Instant])
                .interaction(&[Card::JiangYanggu])
                .actions(&[
                    ME.casts(JOURNEY),
                    Resolve,
                    // The graveyard's land must be found, and the library's card may be.
                    ME.picks(Card::Island),
                    ME.picks_up_to(Card::JiangYanggu),
                    ME.has(Zone::Hand, Card::Island, 1),
                    ME.has(Zone::Hand, Card::JiangYanggu, 1),
                ]),
        ];
}
