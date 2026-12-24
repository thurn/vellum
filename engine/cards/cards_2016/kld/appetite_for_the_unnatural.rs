// Generated from the card store by `just card header`: notes go below the end marker.
//! Appetite for the Unnatural {2}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. You gain 2 life.
// End of the generated card header.
// Provisional (unread fbd7fa1fa571, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppetiteForTheUnnatural
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
