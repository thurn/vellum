// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrin's Unmaking {1}{U}
//! Instant
//!
//! Return target permanent to its owner's hand if that permanent shares a color with the most
//! common color among all permanents or a color tied for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrinsUnmaking
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&if_then(
            Condition::Is(target(), Filter::SharesMostCommonColor),
            &return_to_hand(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Permanent)),
    ])])
    .card();
