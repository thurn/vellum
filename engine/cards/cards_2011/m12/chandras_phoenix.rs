// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Phoenix {1}{R}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Whenever an opponent is dealt damage by a red instant or sorcery spell you control or by a red
//! planeswalker you control, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static RED_SPELL_OR_WALKER: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Colors(Colors::RED),
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::InZone(Zone::Stack),
        Filter::Whose(&Players::You),
    ]),
    Filter::All(&[
        Filter::Colors(Colors::RED),
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]),
]);

pub static CARD: CardDef = Printed::ChandrasPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            Subject::A(RED_SPELL_OR_WALKER),
            Dealing::Any,
            DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .in_zones(ZoneSet::GRAVEYARD)
    .effect(&return_to_hand(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chandra Nalaar's damage to an opponent returns Chandra's Phoenix")
            .interaction(&[Card::ChandraNalaar])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Chandra Nalaar"])
            .graveyard(P0, &["Chandra's Phoenix"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate(P0, "Chandra Nalaar", 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Chandra's Phoenix"),
                    count: 1,
                }),
            ]),
        Scenario::new("Lightning Bolt to an opponent returns Chandra's Phoenix")
            .interaction(&[Card::LightningBolt])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Mountain"])
            .hand(P0, &["Lightning Bolt"])
            .graveyard(P0, &["Chandra's Phoenix"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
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
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Chandra's Phoenix"),
                    count: 1,
                }),
            ]),
    ];
}
