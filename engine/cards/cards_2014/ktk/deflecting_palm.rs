// Generated from the card store by `just card header`: notes go below the end marker.
//! Deflecting Palm {R}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to you this turn, prevent that damage.
//! If damage is prevented this way, Deflecting Palm deals that much damage to that source's
//! controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeflectingPalm
    .abilities(&[Ability::spell().effect(&prevent_next_to_you_and_damage_controller())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Deflecting Palm prevents a bolt and deals its damage to the bolt's controller",
        )
        .interaction(&[
            Card::SatyrFiredancer,
            Card::SilvercoatLion,
            Card::LightningBolt,
        ])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Mountain, Card::Plains, Card::SatyrFiredancer])
        .hand(P0, &[Card::DeflectingPalm])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::SilvercoatLion, Card::Mountain])
        .hand(P1, &[Card::LightningBolt])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::cast(P1, Card::LightningBolt),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::cast(P0, Card::DeflectingPalm),
            Action::choose(P0, DecisionKind::ChooseObject, Card::LightningBolt),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(Card::DeflectingPalm),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::LightningBolt),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(Card::SilvercoatLion),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
        ]),
        Scenario::new(
            "Deflecting Palm prevents an attacker's damage and deals it back to its controller",
        )
        .interaction(&[Card::Plateau])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[Card::Plateau, Card::Plateau])
        .hand(P0, &[Card::DeflectingPalm])
        .library(P0, &[Card::Island; 20])
        .battlefield(P1, &[Card::GoblinPiker])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::cast(P0, Card::DeflectingPalm),
            Action::choose(P0, DecisionKind::ChooseObject, Card::GoblinPiker),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, Card::GoblinPiker),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 18,
            }),
        ]),
    ];
}
