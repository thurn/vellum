// Generated from the card store by `just card header`: notes go below the end marker.
//! Bioengineered Future {1}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
//! Each creature you control enters with an additional +1/+1 counter on it for each land that
//! entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::BioengineeredFuture
    .abilities(&[
        when_enters(&create_tokens(you(), &LANDER, 1)),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            CounterKind::PlusOne,
            &Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
        )),
    ])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
