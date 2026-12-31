// Generated from the card store by `just card header`: notes go below the end marker.
//! Jinxed Ring {2}
//! Artifact
//!
//! Whenever a nontoken permanent is put into your graveyard from the battlefield, this artifact
//! deals 1 damage to you.
//! Sacrifice a creature: Target opponent gains control of this artifact. (This effect lasts
//! indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::JinxedRing
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    Subject::A(Filter::Not(&Filter::Token)),
                )
                .whose(Players::You)
            },
        )
        .effect(&deal_damage_to(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(creature())]))
            .target(&TargetSpec::opponent())
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Jinxed Ring given away by Legerdemain damages its new controller as Shatterstorm resolves",
    )
    .interaction(&[Card::BondedConstruct, Card::Legerdemain, Card::Shatterstorm])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Mountain",
            "Mountain",
            "Mountain",
            "Mountain",
            "Mountain",
            "Mountain",
            "Island",
            "Island",
            "Jinxed Ring",
        ],
    )
    .hand(P0, &["Legerdemain", "Shatterstorm"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Bonded Construct", "Bonded Construct"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Legerdemain"),
        Action::choose(P0, DecisionKind::Target, "Jinxed Ring"),
        Action::cast(P0, "Shatterstorm"),
        Action::pass(P1),
        Action::choose(P1, DecisionKind::TriggerOrder, "Jinxed Ring"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Legerdemain"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Shatterstorm"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Jinxed Ring"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Bonded Construct"),
            count: 2,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 18,
        }),
    ])];
}
