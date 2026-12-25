// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Champion {2}{R}{R}
//! Creature — Human Barbarian, 3/2
//!
//! Haste
//! Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, it deals 3 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 45385bf94025, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonChampion
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::echo(mana("{2}{R}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
