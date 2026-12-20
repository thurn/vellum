// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor of Shadows {B}
//! Instant
//!
//! Until end of turn, target creature gets +1/+0 and gains indestructible. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 2099e966e638: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorOfShadows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
