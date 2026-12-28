// Generated from the card store by `just card header`: notes go below the end marker.
//! HYDRA Assault Robot {1}{R}
//! Artifact Creature — Robot Villain, 1/3
//!
//! Whenever another Villain and/or artifact you control enters, this creature deals 1 damage to
//! target opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Villain),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::HydraAssaultRobot
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 1))])
    .card();
