// Generated from the card store by `just card header`: notes go below the end marker.
//! Grotesque Mutation {1}{B}
//! Instant
//!
//! Target creature gets +3/+1 and gains lifelink until end of turn. (Damage dealt by the creature
//! also causes its controller to gain that much life.)
// End of the generated card header.
// Phase draft 28c9a416e839: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrotesqueMutation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
