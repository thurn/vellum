// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Mold {2}{G}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or land.
// End of the generated card header.
// Provisional (unread 909dae975dc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingMold
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
