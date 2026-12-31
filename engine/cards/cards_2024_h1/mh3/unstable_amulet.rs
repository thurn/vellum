// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Amulet {1}{R}
//! Artifact
//!
//! When this artifact enters, you get {E}{E} (two energy counters).
//! Whenever you cast a spell from anywhere other than your hand, this artifact deals 1 damage to
//! each opponent.
//! {T}, Pay {E}{E}: Exile the top card of your library. You may play it until you exile another
//! card with this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableAmulet
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::casts_outside_hand(Players::You, Filter::Any))
            .effect(&deal_damage_to(each_opponent(), 1)),
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 2)],
        ))
        .effect(&sequence(&[
            exile_linked(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilAnotherExiledWithThis,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A second card exiled by Unstable Amulet ends the first one's permission")
            .interaction(&[
                Card::Taiga,
                Card::TuneTheNarrative,
                Card::GrizzlyBears,
                Card::BalduvianBears,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::Taiga, Card::Taiga, Card::Island])
            .hand(P0, &[Card::UnstableAmulet, Card::TuneTheNarrative])
            .library(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::Plains,
                    Card::Plains,
                    Card::BalduvianBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::UnstableAmulet),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::UnstableAmulet, 2),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::GrizzlyBears,
                    available: false,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::GrizzlyBears),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::GrizzlyBears),
                    count: 0,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::GrizzlyBears,
                    available: true,
                }),
                Action::cast(P0, Card::TuneTheNarrative),
                Action::activate(P0, Card::UnstableAmulet, 2),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::GrizzlyBears),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::GrizzlyBears),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::BalduvianBears),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::BalduvianBears),
                    count: 0,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::GrizzlyBears,
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::BalduvianBears,
                    available: true,
                }),
                Action::cast(P0, Card::BalduvianBears),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::GrizzlyBears),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BalduvianBears,
                    count: 1,
                }),
            ]),
        Scenario::new("Unstable Amulet lets either half of Fire // Ice be cast from exile")
            .interaction(&[Card::VolcanicIsland, Card::FireIce])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::VolcanicIsland, Card::VolcanicIsland])
            .hand(P0, &[Card::UnstableAmulet])
            .library(
                P0,
                &[
                    Card::FireIce,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::UnstableAmulet),
                Action::activate(P0, Card::UnstableAmulet, 2),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::FireIce,
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::FireIce,
                    available: false,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::FireIce),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::FireIce),
                    count: 0,
                }),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::FireIce,
                    available: true,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: Card::FireIce,
                    available: true,
                }),
                Action::Cast {
                    player: P0,
                    card: Card::FireIce,
                    face: FaceIx::BACK,
                    costs: Castings::NONE,
                },
                Action::choose(P0, DecisionKind::Target, Card::UnstableAmulet),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::UnstableAmulet,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::VolcanicIsland,
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::VolcanicIsland,
                    count: 0,
                }),
            ]),
    ];
}
