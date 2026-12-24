// Generated from the card store by `just card header`: notes go below the end marker.
//! Masterful Flourish {B}
//! Instant
//!
//! Target creature you control gets +1/+0 and gains indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread c37d6738a05b, rulings, ui): `just set debt` says what is left to settle.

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
