// Generated from the card store by `just card header`: notes go below the end marker.
//! Urgent Exorcism {1}{W}
//! Instant
//!
//! Destroy target Spirit or enchantment.
// End of the generated card header.
// Provisional (unread 4f884d8beaba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrgentExorcism
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
