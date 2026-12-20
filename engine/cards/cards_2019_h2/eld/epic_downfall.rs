// Generated from the card store by `just card header`: notes go below the end marker.
//! Epic Downfall {1}{B}
//! Sorcery
//!
//! Exile target creature with mana value 3 or greater.
// End of the generated card header.
// Phase draft e3bf6a3e5987: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicDownfall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_least(3)]),
        ))
        .effect(&exile(target()))])
    .card();
