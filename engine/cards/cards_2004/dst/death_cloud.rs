// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Cloud {X}{B}{B}{B}
//! Sorcery
//!
//! Each player loses X life, discards X cards, sacrifices X creatures of their choice, then
//! sacrifices X lands of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathCloud
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::LoseLife {
            player: each_player(),
            amount: Amount::X,
        },
        Effect::Discard {
            player: each_player(),
            count: Amount::X,
        },
        Effect::SacrificeChosen {
            player: each_player(),
            filter: Filter::Types(Types::CREATURE),
            count: Amount::X,
            distinct_types: Types::NONE,
            other: false,
        },
        Effect::SacrificeChosen {
            player: each_player(),
            filter: Filter::Types(Types::LAND),
            count: Amount::X,
            distinct_types: Types::NONE,
            other: false,
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared, Join::AndShared, Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
