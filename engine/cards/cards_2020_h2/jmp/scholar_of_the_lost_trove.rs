// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of the Lost Trove {5}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! When this creature enters, you may cast target instant, sorcery, or artifact card from your
//! graveyard without paying its mana cost. If an instant or sorcery spell cast this way would be
//! put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::ScholarOfTheLostTrove
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
                Filter::Types(Types::ARTIFACT),
            ]),
            Filter::Whose(&Players::You),
        ])))
        .effect(&may_cast_on(
            you(),
            target(),
            &const { CastTerms::FREE.exiled_instead_if(&INSTANT_OR_SORCERY) },
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("scholar of the lost trove casts a sorcery and exiles it")
            .interaction(&["Divination"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Island"; 7])
            .hand(P0, &["Scholar of the Lost Trove"])
            .graveyard(P0, &["Divination"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Scholar of the Lost Trove"),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Divination",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Divination"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 2,
                }),
            ]),
        Scenario::new("scholar of the lost trove returns an artifact to the battlefield")
            .interaction(&["Orzhov Signet"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Island"; 7])
            .hand(P0, &["Scholar of the Lost Trove"])
            .graveyard(P0, &["Orzhov Signet"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Scholar of the Lost Trove"),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Orzhov Signet",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Orzhov Signet",
                    count: 1,
                }),
            ]),
    ];
}
