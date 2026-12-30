// Generated from the card store by `just card header`: notes go below the end marker.
//! Rousing of Souls {2}{W}
//! Sorcery
//!
//! Parley — Each player reveals the top card of their library. For each nonland card revealed this
//! way, you create a 1/1 white Spirit creature token with flying. Then each player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLANDS: Objects = matching(&Objects::RevealedBy(&Players::EachPlayer), nonland());
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::RousingOfSouls
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        create_tokens_arriving(you(), &SPIRIT, Amount::Count(&NONLANDS), Arrival::NONE),
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
