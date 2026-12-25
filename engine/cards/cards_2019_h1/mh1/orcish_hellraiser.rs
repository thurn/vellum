// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Hellraiser {1}{R}
//! Creature — Orc Warrior, 3/2
//!
//! Echo {R} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature dies, it deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread e5ad519b89a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishHellraiser
    .abilities(&[
        Ability::echo(mana("{R}")),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
