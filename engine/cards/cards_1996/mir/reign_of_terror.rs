// Generated from the card store by `just card header`: notes go below the end marker.
//! Reign of Terror {3}{B}{B}
//! Sorcery
//!
//! Destroy all green creatures or all white creatures. They can't be regenerated. You lose 2 life
//! for each creature that died this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREEN: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::GREEN),
]));
const WHITE: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::WHITE),
]));

pub static CARD: CardDef = Printed::ReignOfTerror
    .abilities(&[Ability::spell().effect(&sequence(&[
        one_of(&[
            destroy_without_regeneration(WHITE),
            destroy_without_regeneration(GREEN),
        ]),
        Effect::LoseLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&matching(&those(), Filter::InZone(Zone::Graveyard))),
            ),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
