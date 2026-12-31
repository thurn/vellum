// Generated from the card store by `just card header`: notes go below the end marker.
//! Slick Sequence {U}{R}
//! Instant
//!
//! Slick Sequence deals 2 damage to any target. If you've cast another spell this turn, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlickSequence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            if_then(
                Condition::Compare(
                    Amount::OTHER_SPELLS_CAST,
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Slick Sequence recast after Remand draws a card")
            .interaction(&[Card::VolcanicIsland, Card::Remand])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                ],
            )
            .hand(P0, &[Card::SlickSequence])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Remand])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SlickSequence),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P1, Card::Remand),
                Action::cast(P0, Card::SlickSequence),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Slick Sequence"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Remand"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
        Scenario::new("another player's spell does not count for Slick Sequence")
            .interaction(&[Card::VolcanicIsland, Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::VolcanicIsland, Card::VolcanicIsland])
            .hand(P0, &[Card::SlickSequence])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SlickSequence),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P1, Card::LightningBolt),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Slick Sequence"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
            ]),
    ];
}
