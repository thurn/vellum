// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper King {2/W}{2/U}{2/B}{2/R}{2/G}
//! Legendary Artifact Creature — Scarecrow, 6/6
//!
//! ({2/W} can be paid with any two mana or with {W}. This card's mana value is 10.)
//! Other Scarecrow creatures you control get +1/+1.
//! Whenever another Scarecrow you control enters, destroy target permanent.
// End of the generated card header.
// Provisional (unread 1892bdac9fe8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Scarecrow),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ReaperKing
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Scarecrow),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("test-costreduction-first")
        .titled("Etherium Sculptor's reduction and Blinkmoth Nexus pay for Reaper King")
        .interaction(&["Blinkmoth Nexus", "Etherium Sculptor"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                "Etherium Sculptor",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
                "Blinkmoth Nexus",
            ],
        )
        .hand(P0, &["Reaper King"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, "Reaper King"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            ME.controls("Reaper King", 1),
        ])];
}
