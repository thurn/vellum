// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Wand {3}
//! Artifact
//!
//! {4}, {T}: Target opponent exiles cards from the top of their library until they exile an instant
//! or sorcery card. You may cast that card without paying its mana cost. Then put the exiled cards
//! that weren't cast this way on the bottom of that library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosWand
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::ExileUntil {
                    player: target_player(),
                    matching: ExileMatch::Card {
                        filter: Filter::AnyOf(&[
                            Filter::Types(Types::INSTANT),
                            Filter::Types(Types::SORCERY),
                        ]),
                        below: None,
                    },
                    when_found: &may_cast_free(you(), those()),
                },
                put_into_library(those(), LibraryPosition::BottomRandom),
            ]))],
    )
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAND: &str = Card::ChaosWand;
    const HIT: &str = Card::Divination;

    const fn wand(name: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island, WAND],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, library)
    }

    pub const SCENARIOS: &[Scenario] = &[
        wand(
            "Chaos Wand casts the card it finds for free",
            &[Card::Forest, HIT, Card::Swamp],
        )
        .interaction(&[HIT])
        .actions(&[
            ME.activates(WAND, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, HIT),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.has(Zone::Graveyard, HIT, 1),
            THEM.has(Zone::Library, Card::Forest, 1),
            THEM.has(Zone::Library, Card::Swamp, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
        wand(
            "A declined card goes to the bottom with the rest",
            &[Card::Forest, HIT, Card::Swamp],
        )
        .interaction(&[HIT])
        .actions(&[
            ME.activates(WAND, 0),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has_cards(Zone::Hand, 0),
            THEM.has(Zone::Library, HIT, 1),
            THEM.has(Zone::Library, Card::Forest, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
        wand(
            "With no instant or sorcery the whole library goes back",
            &[Card::Forest, Card::Swamp],
        )
        .actions(&[
            ME.activates(WAND, 0),
            Resolve,
            THEM.has_cards(Zone::Library, 2),
            THEM.has_cards(Zone::Exile, 0),
        ]),
        Scenario::new("testchaoswant")
            .titled("Chaos Wand casts the instant or sorcery it finds in an opponent's library")
            .interaction(&["Blood Tithe"])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &["Chaos Wand", "Plains", "Plains", "Plains", "Plains"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Swamp", "Swamp", "Swamp", "Blood Tithe", "Island"])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Chaos Wand", 0),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Blood Tithe",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: Some("Island"),
                    count: 1,
                }),
            ]),
    ];
}
