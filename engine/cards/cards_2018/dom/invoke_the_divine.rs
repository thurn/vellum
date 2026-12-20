// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke the Divine {2}{W}
//! Instant
//!
//! Destroy target artifact or enchantment. You gain 4 life.
// End of the generated card header.
// Phase draft aac6ca6eb0ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvokeTheDivine
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .card();
