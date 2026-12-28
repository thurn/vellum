// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastating Dreams {R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard X cards at random.
//! Each player sacrifices X lands of their choice. Devastating Dreams deals X damage to each
//! creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevastatingDreams
    .additional_cost(&[CostPart::discard_at_random_x()])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::SacrificeChosen {
            player: each_player(),
            filter: Filter::Types(Types::LAND),
            count: Amount::X,
            distinct_types: Types::NONE,
            other: false,
        },
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::X,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
