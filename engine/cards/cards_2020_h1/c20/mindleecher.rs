// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindleecher {4}{B}{B}
//! Creature — Nightmare, 5/5
//!
//! Mutate {4}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Flying
//! Whenever this creature mutates, exile the top card of each opponent's library face down. You may
//! look at and play those cards for as long as they remain exiled.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindleecher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
        Ability::triggered(&Trigger::MUTATES).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::EachOpponent, 1),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .casting(&[CastingOption::mutate(mana("{4}{B}"), 0)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEECHER: &str = Card::Mindleecher;
    const BEARS: &str = Card::GrizzlyBears;

    /// Casts Mindleecher for its mutate cost.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: LEECHER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mindleecher exiles a card from each opponent and lets you play it")
            .seats(3)
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[LEECHER])
            .library(P1, &[Card::Mountain, Card::Island])
            .library(P2, &[Card::Forest, Card::Island])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                Resolve,
                Player(P1).has(Zone::Exile, Card::Mountain, 1),
                Player(P2).has(Zone::Exile, Card::Forest, 1),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        Scenario::new("Mindleecher over a creature: only you see the face of the exiled card")
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[LEECHER])
            .library(P1, &[Card::Mountain, Card::Island])
            .actions(&[
                MUTATE,
                Resolve,
                ME.yes(),
                Resolve,
                ME.pt(LEECHER, 5, 5),
                Player(P1).has(Zone::Exile, Card::Mountain, 1),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 1),
            ]),
    ];
}
