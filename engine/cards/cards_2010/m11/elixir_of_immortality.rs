// Generated from the card store by `just card header`: notes go below the end marker.
//! Elixir of Immortality {1}
//! Artifact
//!
//! {2}, {T}: You gain 5 life. Shuffle this artifact and your graveyard into their owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&this(), &graveyard_of(&Players::You));
const OWNED_BY_OPPONENT: Condition = Condition::Is(this(), Filter::Owned(&Players::EachOpponent));

pub static CARD: CardDef = Printed::ElixirOfImmortality
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            gain_life(you(), 5),
            if_else(
                OWNED_BY_OPPONENT,
                &sequence(&[
                    shuffle_into(Players::OwnerOf(this()), this()),
                    shuffle_into(you(), graveyard_of(&Players::You)),
                ]),
                &shuffle_into(you(), BOTH),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELIXIR: &str = Card::ElixirOfImmortality;
    const STEAL: &str = Card::StealArtifact;

    pub const SCENARIOS: &[Scenario] = &[
        // Under its non-owner's control, the Elixir goes to its owner's library, and only
        // its controller's graveyard is shuffled away: its owner's graveyard stays.
        Scenario::new("a stolen Elixir goes to its owner's library")
            .interaction(&[STEAL])
            .hand(P0, &[STEAL])
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(P1, &[ELIXIR])
            .graveyard(P0, &[Card::Forest])
            .graveyard(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(STEAL),
                Resolve,
                ME.controls(ELIXIR, 1),
                ME.activates(ELIXIR, 0),
                Resolve,
                ME.life(25),
                ME.has(Zone::Library, Card::Forest, 1),
                ME.has(Zone::Graveyard, Card::Forest, 0),
                THEM.has(Zone::Library, ELIXIR, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        // Both players' libraries are shuffled when a stolen Elixir is activated, even when
        // its controller's graveyard is empty (CR 701.24d).
        Scenario::new("a stolen Elixir with an empty graveyard shuffles both players' libraries")
            .interaction(&[STEAL, Card::CosisTrickster])
            .hand(P0, &[STEAL])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::CosisTrickster,
                ],
            )
            .battlefield(P1, &[ELIXIR, Card::CosisTrickster])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(STEAL),
                Resolve,
                ME.controls(ELIXIR, 1),
                ME.activates(ELIXIR, 0),
                Resolve,
                Resolve,
                THEM.yes(),
                Resolve,
                ME.yes(),
                ME.life(25),
                THEM.has(Zone::Library, ELIXIR, 1),
                ME.counters(Card::CosisTrickster, CounterKind::PlusOne, 1),
                THEM.counters(Card::CosisTrickster, CounterKind::PlusOne, 1),
            ]),
        // When you own the Elixir, only your library is shuffled, and only once.
        Scenario::new("your own Elixir shuffles only your library once")
            .interaction(&[Card::CosisTrickster])
            .battlefield(
                P0,
                &[ELIXIR, Card::Island, Card::Island, Card::CosisTrickster],
            )
            .battlefield(P1, &[Card::CosisTrickster])
            .graveyard(P0, &[Card::Forest])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.activates(ELIXIR, 0),
                Resolve,
                Resolve,
                THEM.yes(),
                ME.life(25),
                ME.has(Zone::Library, ELIXIR, 1),
                ME.has(Zone::Library, Card::Forest, 1),
                ME.has(Zone::Graveyard, Card::Forest, 0),
                THEM.counters(Card::CosisTrickster, CounterKind::PlusOne, 1),
                ME.counters(Card::CosisTrickster, CounterKind::PlusOne, 0),
            ]),
    ];
}
