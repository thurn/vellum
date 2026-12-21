// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctify {1}{W}
//! Sorcery
//!
//! Destroy target artifact or enchantment. You gain 3 life.
// End of the generated card header.
// Phase draft 27ed56c44ddb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sanctify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
