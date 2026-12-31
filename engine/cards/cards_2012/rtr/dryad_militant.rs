// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad Militant {G/W}
//! Creature — Dryad Soldier, 2/1
//!
//! ({G/W} can be paid with either {G} or {W}.)
//! If an instant or sorcery card would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DryadMilitant
    .abilities(&[Ability::replacing(&Replacement::put_into(
        &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Zone::Graveyard,
        Zone::Exile,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dryad Militant exiles a resolved instant")
            .interaction(&[Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::DryadMilitant])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::LightningBolt),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::LightningBolt),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(Card::LightningBolt),
                    count: 0,
                }),
            ]),
        Scenario::new("Dryad Militant destroyed by Terminate does not exile Terminate")
            .interaction(&[Card::Terminate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain, Card::Swamp])
            .hand(P0, &[Card::Terminate])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::DryadMilitant])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Terminate),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(Card::Terminate),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Terminate),
                    count: 1,
                }),
            ]),
    ];
}
