// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Serpent {2}{B}{B}
//! Instant
//!
//! Exile target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 552747ae0920, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheSerpent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
