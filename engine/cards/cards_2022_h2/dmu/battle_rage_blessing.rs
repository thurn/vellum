// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle-Rage Blessing {1}{B}
//! Instant
//!
//! Target creature gains deathtouch and indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 01c447a959aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleRageBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
