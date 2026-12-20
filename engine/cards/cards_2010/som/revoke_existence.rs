// Generated from the card store by `just card header`: notes go below the end marker.
//! Revoke Existence {1}{W}
//! Sorcery
//!
//! Exile target artifact or enchantment.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevokeExistence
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
