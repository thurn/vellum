// Generated from the card store by `just card header`: notes go below the end marker.
//! Masterful Flourish {B}
//! Instant
//!
//! Target creature you control gets +1/+0 and gains indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft c37d6738a05b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterfulFlourish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
