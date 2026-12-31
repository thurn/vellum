// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil Tracer {1}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {1}{U}, Tap two untapped Wizards you control: Copy target instant or sorcery spell. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (unread b94fc381bac4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SigilTracer
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )],
    ))
    .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
    .effect(&copy_spell(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testsigiltracer")
        .titled("Heartstone lets Sigil Tracer copy Lightning Bolt for one less")
        .interaction(&["Heartstone", "Lightning Bolt"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                "Island",
                "Island",
                "Sigil Tracer",
                "Heartstone",
                "Fugitive Wizard",
            ],
        )
        .library(P0, &["Island"; 20])
        .battlefield(P1, &["Mountain"])
        .hand(P1, &["Lightning Bolt"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::pass(P1),
            Action::pass(P1),
            Action::cast(P1, "Lightning Bolt"),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::activate(P0, "Sigil Tracer", 0),
            Action::choose(P0, DecisionKind::ChooseObject, "Fugitive Wizard"),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some("Lightning Bolt"),
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: "Fugitive Wizard",
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 17,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: "Island",
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: "Island",
                count: 0,
            }),
        ])];
}
