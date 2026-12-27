// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Goblins {2}{R}
//! Creature — Goblin Warrior, 0/3
//!
//! Domain — {3}: This creature gets +1/+0 until end of turn for each basic land type among lands
//! you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingGoblins
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .domain()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
