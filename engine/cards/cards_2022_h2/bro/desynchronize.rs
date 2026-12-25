// Generated from the card store by `just card header`: notes go below the end marker.
//! Desynchronize {4}{U}
//! Instant
//!
//! Target nonland permanent's owner puts it on their choice of the top or bottom of their library.
//! Scry 2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Desynchronize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::TopOrBottom),
            scry(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
