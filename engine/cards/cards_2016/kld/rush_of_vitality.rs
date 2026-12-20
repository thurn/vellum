// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Vitality {1}{B}
//! Instant
//!
//! Target creature gets +1/+0 and gains lifelink and indestructible until end of turn. (Damage
//! dealt by that creature also causes its controller to gain that much life, and it can't be
//! destroyed by damage or effects that say "destroy.")
// End of the generated card header.
// Phase draft 65dc952f9faf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushOfVitality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
