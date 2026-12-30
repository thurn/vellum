// Generated from the card store by `just card header`: notes go below the end marker.
//! Toph, Greatest Earthbender {2}{R}{G}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! When Toph enters, earthbend X, where X is the amount of mana spent to cast her.
//! Land creatures you control have double strike.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TophGreatestEarthbender
    .abilities(&[
        when_enters(&earthbend(
            target(),
            Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        ))
        .target(&earthbend_target()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
