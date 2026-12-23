// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithobraking {2}{R}
//! Instant
//!
//! Create a Lander token. Then you may sacrifice an artifact. When you do, Lithobraking deals 2
//! damage to each creature. (A Lander token is an artifact with "{2}, {T}, Sacrifice this token:
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::Lithobraking
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &LANDER, 1),
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(2),
        }),
    ])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
