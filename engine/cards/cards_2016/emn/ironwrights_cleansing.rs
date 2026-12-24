// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironwright's Cleansing {2}{W}
//! Sorcery
//!
//! Exile target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 787c3a7a2c7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronwrightsCleansing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
