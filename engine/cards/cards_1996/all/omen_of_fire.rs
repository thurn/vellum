// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen of Fire {3}{R}{R}
//! Instant
//!
//! Return all Islands to their owners' hands. Each player sacrifices a Plains or a white permanent
//! of their choice for each white permanent they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmenOfFire
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(Filter::Subtype(Subtype::Island))),
        Effect::SacrificeChosen {
            player: each_player(),
            filter: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Colors(Colors::WHITE),
            ]),
            count: Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Colors(Colors::WHITE),
            )),
            distinct_types: Types::NONE,
            other: false,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
