// Generated from the card store by `just card header`: notes go below the end marker.
//! Curie, Emergent Intelligence {1}{U}
//! Legendary Artifact Creature — Robot, 1/3
//!
//! Whenever Curie deals combat damage to a player, draw cards equal to its base power.
//! {1}{U}, Exile another nontoken artifact creature you control: Curie becomes a copy of the exiled
//! creature, except it has "Whenever this creature deals combat damage to a player, draw cards
//! equal to its base power."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMBAT_DRAW: Ability =
    Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
        player: you(),
        count: Amount::BasePower(this()),
    });

const EXILE_OTHER_ARTIFACT_CREATURE: CostPart = CostPart::exile_other(
    1,
    Zone::Battlefield,
    Filter::All(&[
        nontoken(),
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
);

pub static CARD: CardDef = Printed::CurieEmergentIntelligence
    .abilities(&[
        COMBAT_DRAW,
        Ability::activated(Cost::of(mana("{1}{U}"), &[EXILE_OTHER_ARTIFACT_CREATURE])).effect(
            &become_copy_except(this(), Objects::Paid(CostAction::Exile), ExceptIx::new(0)),
        ),
    ])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[COMBAT_DRAW])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Curie draws equal to its base power even when pumped")
            .interaction(&[Card::GiantGrowth])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::CurieEmergentIntelligence, Card::Forest])
            .hand(P0, &[Card::GiantGrowth])
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::GiantGrowth),
                Resolve,
                ME.passes(),
                ME.attacks_with(Card::CurieEmergentIntelligence),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Curie exiles another artifact creature to copy it and draws its base power")
            .interaction(&[Card::MyrEnforcer])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::CurieEmergentIntelligence,
                    Card::MyrEnforcer,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(Card::CurieEmergentIntelligence, 1),
                Resolve,
                ME.has(Zone::Exile, Card::MyrEnforcer, 1),
                ME.controls(Card::MyrEnforcer, 1),
                ME.passes(),
                ME.attacks_with(Card::MyrEnforcer),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.has_cards(Zone::Hand, 4),
            ]),
        Scenario::new(
            "Curie draws equal to last-known base power when killed in response to its trigger",
        )
        .interaction(&[Card::LightningBolt])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[Card::CurieEmergentIntelligence])
        .battlefield(P1, &[Card::Mountain])
        .hand(P1, &[Card::LightningBolt])
        .library(P0, &[Card::Island, Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            THEM.passes(),
            ME.attacks_with(Card::CurieEmergentIntelligence),
            THEM.passes(),
            THEM.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(Card::CurieEmergentIntelligence),
            Resolve,
            ME.controls(Card::CurieEmergentIntelligence, 0),
            THEM.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
        Scenario::new("Curie copies what an exiled Synth Infiltrator was copying")
            .interaction(&[Card::SynthInfiltrator])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::CurieEmergentIntelligence,
                    Card::GrizzlyBears,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::SynthInfiltrator])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::SynthInfiltrator),
                ME.answers(DecisionKind::ManaPayment, Pick::Done),
                Resolve,
                ME.answers(
                    DecisionKind::ChooseUpTo,
                    Pick::Card {
                        card: Card::GrizzlyBears,
                    },
                ),
                ME.controls(Card::GrizzlyBears, 2),
                // Exile the Synth Infiltrator (currently a 2/2 Grizzly Bears artifact creature).
                ME.activates(Card::CurieEmergentIntelligence, 1),
                Resolve,
                ME.has(Zone::Exile, Card::SynthInfiltrator, 1),
                // Curie became a 2/2 Grizzly Bears (not a 0/0 Synth Infiltrator that dies to SBA).
                ME.controls(Card::GrizzlyBears, 2),
            ]),
    ];
}
