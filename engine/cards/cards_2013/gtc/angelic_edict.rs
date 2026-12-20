// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Edict {4}{W}
//! Sorcery
//!
//! Exile target creature or enchantment.
// End of the generated card header.
// Phase draft 2d90dd823e84: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicEdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
