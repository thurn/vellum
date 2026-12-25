// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Keybearer {3}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, unlock a locked door of up to one target
//! Room you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ROOM_YOU_CONTROL: TargetSpec = TargetSpec::up_to(
    1,
    TargetKind::Permanent,
    Filter::All(&[Filter::Subtype(Subtype::Room), yours()]),
);

pub static CARD: CardDef = Printed::GhostlyKeybearer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&unlock_a_door(target()))
            .target(&ROOM_YOU_CONTROL),
    ])
    .card();
