// Generated from the card store by `just card header`: notes go below the end marker.
//! Deglamer {1}{G}
//! Instant
//!
//! Choose target artifact or enchantment. Its owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deglamer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&shuffle_into(owner_of(target()), target()))])
    .wordings(&[Wording::of(0).says_owner_shuffles()])
    .card();
