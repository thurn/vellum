// Generated from the card store by `just card header`: notes go below the end marker.
//! Elixir of Immortality {1}
//! Artifact
//!
//! {2}, {T}: You gain 5 life. Shuffle this artifact and your graveyard into their owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&this(), &graveyard_of(&Players::You));

pub static CARD: CardDef = Printed::ElixirOfImmortality
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            gain_life(you(), 5),
            shuffle_into(Players::OwnerOf(BOTH), BOTH),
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
    ];
}
