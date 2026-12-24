// Generated from the card store by `just card header`: notes go below the end marker.
//! Atraxa's Fall {1}{G}
//! Sorcery
//!
//! Destroy target artifact, battle, enchantment, or creature with flying.
// End of the generated card header.
// Provisional (unread 93a6a1eb1aa0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtraxasFall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::BATTLE),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
