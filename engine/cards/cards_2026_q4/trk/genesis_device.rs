// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Device {2}{G}
//! Legendary Artifact
//!
//! When Genesis Device enters, search your library for a basic land card or Planet card, put it
//! onto the battlefield tapped, then shuffle.
//! {3}{G}{G}, {T}, Sacrifice Genesis Device: Sacrifice any number of lands you control, then search
//! your library for up to that many land cards, put them onto the battlefield tapped, then shuffle.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenesisDevice
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Planet),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::activated(Cost::of(
            mana("{3}{G}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            choose_any_number(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
            // A search for no cards doesn't shuffle, and this one must.
            if_else(
                Condition::Did,
                &Effect::Search {
                    player: Players::You,
                    filter: Filter::Types(Types::LAND),
                    count: Amount::ThatMany,
                    found: Found::OntoBattlefieldTapped,
                },
                &shuffle(you()),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Genesis Device shuffles though it sacrificed no land")
                .interaction(&[Card::CosisTrickster])
                .battlefield(
                    P0,
                    &[
                        Card::GenesisDevice,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .battlefield(P1, &[Card::CosisTrickster])
                .library(P0, &[Card::Mountain, Card::Swamp])
                .actions(&[
                    ME.activates(Card::GenesisDevice, 1),
                    Resolve,
                    ME.done_picking(),
                    stack(1),
                ]),
        ];
}
