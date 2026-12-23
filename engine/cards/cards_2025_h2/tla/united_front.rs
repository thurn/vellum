// Generated from the card store by `just card header`: notes go below the end marker.
//! United Front {X}{W}{W}
//! Sorcery
//!
//! Create X 1/1 white Ally creature tokens, then put a +1/+1 counter on each creature you control.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: United Front
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::UnitedFront
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &ALLY, Amount::X, Arrival::NONE),
        add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ]))])
    .card()
    .creating(&[&ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
