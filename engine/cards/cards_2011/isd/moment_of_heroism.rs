// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Heroism {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains lifelink until end of turn. (Damage dealt by the creature
//! also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (unread 9a94a5d58b1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfHeroism
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
