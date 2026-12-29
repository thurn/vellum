// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthbending Student {2}{G}
//! Creature — Human Warrior Ally, 1/3
//!
//! When this creature enters, earthbend 2. (Target land you control becomes a 0/0 creature with
//! haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to
//! the battlefield tapped.)
//! Land creatures you control have vigilance. (Attacking doesn't cause them to tap.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthbendingStudent
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(2))).target(&earthbend_target()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
