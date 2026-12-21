// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Torment {2}{B}
//! Instant
//!
//! Destroy target creature or enchantment. You lose 2 life.
// End of the generated card header.
// Phase draft e582f625251d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheringTorment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), lose_life(you(), 2)]))])
    .card();
