// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Cagebreakers {4}{G}
//! Creature — Human Rogue, 3/4
//!
//! Whenever this creature attacks, create a 2/2 green Wolf creature token that's tapped and
//! attacking for each creature card in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kessig Cagebreakers
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::KessigCagebreakers
    .abilities(&[whenever_attacks(&create_tokens_arriving(
        you(),
        &WOLF,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )),
        Arrival::attacking(each_opponent()),
    ))])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
