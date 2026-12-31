// Generated from the card store by `just card header`: notes go below the end marker.
//! Undiscovered Paradise
//! Land
//!
//! {T}: Add one mana of any color. During your next untap step, as you untap your permanents,
//! return this land to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndiscoveredParadise
    .abilities(&[Ability::mana_then(
        Cost::TAP,
        &sequence(&[
            add_mana(you(), ManaSet::any_color(1)),
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::ReturnAsYouUntap(this()))),
        ]),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARADISE: &str = Card::UndiscoveredParadise;

    pub const SCENARIOS: &[Scenario] = &[
        // It returns in its controller's next untap step and not in the opponent's.
        Scenario::new("a tapped Undiscovered Paradise returns as you untap")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[PARADISE])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.tapped(PARADISE, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.controls(PARADISE, 1),
                advance_to(3, TurnStep::Upkeep),
                ME.controls(PARADISE, 0),
                ME.has(Zone::Hand, PARADISE, 1),
            ]),
        Scenario::new("an Undiscovered Paradise that made no mana stays")
            .battlefield(P0, &[PARADISE])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[advance_to(3, TurnStep::Upkeep), ME.controls(PARADISE, 1)]),
        // It returns though it can't untap (its 2004-10-04 ruling).
        Scenario::new("an Undiscovered Paradise that can't untap still returns")
            .interaction(&[Card::LightningBolt, Card::BackToBasics])
            .battlefield(P0, &[PARADISE])
            .battlefield(P1, &[Card::BackToBasics])
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.has(Zone::Hand, PARADISE, 1),
            ]),
        Scenario::new(
            "Undiscovered Paradise stays on the battlefield until its controller's next untap step",
        )
        .interaction(&[Card::HonorGuard])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &["Undiscovered Paradise"])
        .hand(P0, &["Honor Guard"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Honor Guard"),
            Action::pass(P1),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::Draw,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Honor Guard",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Undiscovered Paradise",
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some("Undiscovered Paradise"),
                count: 1,
            }),
        ]),
    ];
}
