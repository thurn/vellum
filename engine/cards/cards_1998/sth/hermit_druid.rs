// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermit Druid {1}{G}
//! Creature — Human Druid, 1/1
//!
//! {G}, {T}: Reveal cards from the top of your library until you reveal a basic land card. Put that
//! card into your hand and all other cards revealed this way into your graveyard.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HermitDruid
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&reveal_until_then(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ]),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Graveyard,
                matches: 1,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRUID: &str = Card::HermitDruid;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Hermit Druid finds a Forest third from the top")
            .battlefield(P0, &[DRUID, Card::Forest])
            .library(
                P0,
                &[
                    Prop::NonbasicLand,
                    Prop::Instant,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(DRUID, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Graveyard, Prop::NonbasicLand, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 1),
                ME.library_top(&[Card::Island]),
            ]),
        Scenario::new("Hermit Druid with no basic land puts every card into the graveyard")
            .battlefield(P0, &[DRUID, Card::Forest])
            .library(P0, &[Prop::NonbasicLand, Prop::Instant])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(DRUID, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 0),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        Scenario::new("Hermit Druid with a basic land on top puts nothing into the graveyard")
            .battlefield(P0, &[DRUID, Card::Forest])
            .library(P0, &[Card::Swamp, Prop::Instant])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(DRUID, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Graveyard, 0),
                ME.library_top(&[Prop::Instant]),
            ]),
    ];
}
