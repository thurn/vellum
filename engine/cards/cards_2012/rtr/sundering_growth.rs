// Generated from the card store by `just card header`: notes go below the end marker.
//! Sundering Growth {G/W}{G/W}
//! Instant
//!
//! Destroy target artifact or enchantment, then populate. (Create a token that's a copy of a
//! creature token you control.)
// End of the generated card header.
// Provisional (unread ecb29cb444ab, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderingGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), populate()]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
