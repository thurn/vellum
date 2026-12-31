// Generated from the card store by `just card header`: notes go below the end marker.
//! Footlight Fiend {B/R}
//! Creature — Devil, 1/1
//!
//! When this creature dies, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9497d1dae34f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootlightFiend
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Footlight Fiend sacrificed to Phyrexian Vault deals damage before the Vault draws",
    )
    .interaction(&[Card::PhyrexianVault])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &["Mountain", "Mountain", "Footlight Fiend", "Phyrexian Vault"],
    )
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::activate(P0, "Phyrexian Vault", 0),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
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
            card: None,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Footlight Fiend"),
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: "Phyrexian Vault",
            count: 1,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: "Phyrexian Vault",
            count: 0,
        }),
    ])];
}
