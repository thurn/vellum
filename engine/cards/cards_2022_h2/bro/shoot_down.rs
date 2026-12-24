// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoot Down {3}{G}
//! Sorcery
//!
//! Exile target artifact, enchantment, or creature with flying.
// End of the generated card header.
// Provisional (unread 5223505a9886, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShootDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
