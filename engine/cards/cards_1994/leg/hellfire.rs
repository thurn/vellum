// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellfire {2}{B}{B}{B}
//! Sorcery
//!
//! Destroy all nonblack creatures. Hellfire deals X plus 3 damage to you, where X is the number of
//! creatures that died this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hellfire
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]))),
        Effect::DealDamage {
            to: Recipients::Players(you()),
            amount: Amount::Plus(
                3,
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
