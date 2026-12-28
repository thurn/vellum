// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblation {2}{W}
//! Instant
//!
//! The owner of target nonland permanent shuffles it into their library, then draws two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oblation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            shuffle_into(owner_of(target()), target()),
            draw(owner_of(target()), 2),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
