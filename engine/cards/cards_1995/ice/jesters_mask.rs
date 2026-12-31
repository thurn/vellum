// Generated from the card store by `just card header`: notes go below the end marker.
//! Jester's Mask {5}
//! Artifact
//!
//! This artifact enters tapped.
//! {1}, {T}, Sacrifice this artifact: Target opponent puts the cards from their hand on top of
//! their library. Search that player's library for that many cards. That player puts those cards
//! into their hand, then shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEY: Players = target_player();

pub static CARD: CardDef = Printed::JestersMask
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                put_into_library(
                    cards_in(Zone::Hand, &THEY, Filter::Any),
                    LibraryPosition::Top,
                ),
                Effect::SearchZones {
                    searcher: you(),
                    owner: &THEY,
                    zones: &[Zone::Library],
                    filter: Filter::Any,
                    count: Amount::ThatMany,
                    found: Found::ToHand,
                    either: false,
                },
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASK: &str = Card::JestersMask;
    const TRICKSTER: &str = Card::CosisTrickster;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // "Then shuffles" with no card in that hand too, which Cosi's Trickster sees.
        Scenario::new("an empty hand still has its owner's library shuffled")
            .interaction(&[TRICKSTER])
            .battlefield(P0, &[MASK, ISLAND, TRICKSTER])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.activates(MASK, 1),
                ME.yes(),
                ME.counters(TRICKSTER, CounterKind::PlusOne, 1),
            ]),
    ];
}
