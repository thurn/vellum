// Generated from the card store by `just card header`: notes go below the end marker.
//! Selvala's Charge {4}{G}
//! Sorcery
//!
//! Parley — Each player reveals the top card of their library. For each nonland card revealed this
//! way, you create a 3/3 green Elephant creature token. Then each player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLANDS: Objects = matching(&Objects::RevealedBy(&Players::EachPlayer), nonland());
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::SelvalasCharge
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        create_tokens_arriving(you(), &ELEPHANT, Amount::Count(&NONLANDS), Arrival::NONE),
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
