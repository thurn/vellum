// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Torment {2}{B}
//! Instant
//!
//! Destroy target creature or enchantment. You lose 2 life.
// End of the generated card header.
// Provisional (unread e582f625251d, rulings, ui): `just set debt` says what is left to settle.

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
