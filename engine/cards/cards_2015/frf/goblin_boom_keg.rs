// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Boom Keg {4}
//! Artifact
//!
//! At the beginning of your upkeep, sacrifice this artifact.
//! When this artifact is put into a graveyard from the battlefield, it deals 3 damage to any
//! target.
// End of the generated card header.
// Provisional (unread 2dbe3b4dbf06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBoomKeg
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice(this())),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
