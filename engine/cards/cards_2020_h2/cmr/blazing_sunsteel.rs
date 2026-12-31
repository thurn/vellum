// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Sunsteel {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each opponent you have.
//! Whenever equipped creature is dealt damage, it deals that much damage to any target.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::BlazingSunsteel
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::PlayerCount(Players::EachOpponent),
                &Amount::Fixed(0),
            )],
        }),
        Ability::triggered(&Trigger::is_dealt_damage(Subject::AttachedTo, false))
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                Objects::TriggeredOn,
                &Recipients::target(SpecIx::new(0)),
                Amount::Carried,
            )),
        Ability::equip(mana("{4}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Blazing Sunsteel deals damage when the equipped creature is dealt damage",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::BlazingSunsteel,
            Card::Memnite,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[Card::LightningBolt])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::activate(P0, Card::BlazingSunsteel, 2),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::LightningBolt),
        Action::choose(P0, DecisionKind::Target, Card::Memnite),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::Memnite),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 17,
        }),
    ])];
}
