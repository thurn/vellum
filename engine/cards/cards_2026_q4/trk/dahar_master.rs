// Generated from the card store by `just card header`: notes go below the end marker.
//! Dahar Master {3}{R}
//! Creature — Klingon Warrior, 4/3
//!
//! When this creature enters, you may sacrifice another nonland permanent. When you do, this
//! creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread c9ba2e47f545, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaharMaster
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Not(&Filter::Types(Types::LAND))),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
