// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of Extus {4}{W/B}{W/B}
//! Sorcery
//!
//! Exile target creature. Exile up to one target instant or sorcery card from a graveyard.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseOfExtus
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ),
        ])
        .effect(&sequence(&[exile(target()), exile(nth_target(1)), learn()]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
