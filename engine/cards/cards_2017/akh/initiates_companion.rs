// Generated from the card store by `just card header`: notes go below the end marker.
//! Initiate's Companion {1}{G}
//! Creature — Cat, 3/1
//!
//! Whenever this creature deals combat damage to a player, untap target creature or land.
// End of the generated card header.
// Phase draft 1a76bf165b97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InitiatesCompanion
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
