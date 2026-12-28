// Generated from the card store by `just card header`: notes go below the end marker.
//! Danitha, Spear of Agony {2}{B}
//! Legendary Creature — Human Knight, 2/2
//!
//! First strike
//! Whenever you cast a spell that targets an opponent or a creature an opponent controls, put a
//! +1/+1 counter on Danitha.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanithaSpearOfAgony
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Both(
                Players::EachOpponent,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                },
            ),
            only: false,
        },
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
