// Generated from the card store by `just card header`: notes go below the end marker.
//! Struggle for Project Purity {3}{U}
//! Enchantment
//!
//! As this enchantment enters, choose Brotherhood or Enclave.
//! • Brotherhood — At the beginning of your upkeep, each opponent draws a card. You draw a card for
//! each card drawn this way.
//! • Enclave — Whenever a player attacks you with one or more creatures, that player gets twice
//! that many rad counters.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a player attacks you with one or more creatures."
const A_PLAYER_ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you());

pub static CARD: CardDef = Printed::StruggleForProjectPurity
    .anchors(&["Brotherhood", "Enclave"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[
                draw(each_opponent(), 1),
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ]))
            .anchored(0),
        Ability::triggered(&A_PLAYER_ATTACKS_YOU)
            .effect(&Effect::AddPlayerCounters {
                player: Players::ThatPlayer,
                kind: CounterKind::Rad,
                count: Amount::Times(2, &Amount::Carried),
            })
            .anchored(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRUGGLE: &str = Card::StruggleForProjectPurity;

    const CAST: Scenario = Scenario::setup()
        .seats(3)
        .battlefield(
            P0,
            &[Card::Island, Card::Island, Card::Island, Card::Island],
        )
        .hand(P0, &[STRUGGLE])
        .library(P0, &[Card::Plains; 6])
        .library(P1, &[Card::Swamp; 6])
        .library(P2, &[Card::Forest; 6]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("Brotherhood draws a card for each card the opponents draw")
            .actions(&[
                ME.casts(STRUGGLE),
                Resolve,
                ME.chooses_anchor("Brotherhood"),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                Player(P1).has(Zone::Hand, Card::Swamp, 2),
                Player(P2).has(Zone::Hand, Card::Forest, 2),
            ]),
        CAST.titled("Brotherhood does not count a card an empty library fails to give")
            .library(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(STRUGGLE),
                Resolve,
                ME.chooses_anchor("Brotherhood"),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        CAST.titled("Enclave gives rad counters for the creatures that attack you only")
            .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
            .actions(&[
                ME.casts(STRUGGLE),
                Resolve,
                ME.chooses_anchor("Enclave"),
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).attacks_with(Card::GrizzlyBears),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                Player(P1).attacks_with(Card::HillGiant),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Resolve,
                Player(P1).player_counters(CounterKind::Rad, 2),
            ]),
    ];
}
