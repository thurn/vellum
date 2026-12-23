// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoot Down {3}{G}
//! Sorcery
//!
//! Exile target artifact, enchantment, or creature with flying.
// End of the generated card header.
// Phase draft 5223505a9886: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
