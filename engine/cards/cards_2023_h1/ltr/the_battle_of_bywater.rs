// Generated from the card store by `just card header`: notes go below the end marker.
//! The Battle of Bywater {1}{W}{W}
//! Sorcery
//!
//! Destroy all creatures with power 3 or greater. Then create a Food token for each creature you
//! control. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TheBattleOfBywater
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(3),
        ]))),
        create_tokens_arriving(
            you(),
            &FOOD,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
