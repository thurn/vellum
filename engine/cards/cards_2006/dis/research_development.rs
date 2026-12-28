// Generated from the card store by `just card header`: notes go below the end marker.
//! Research {G}{U}
//! Instant
//!
//! Shuffle up to four cards you own from outside the game into your library.
//!
//! Development {3}{U}{R}
//! Instant
//!
//! Create a 3/1 red Elemental creature token unless any opponent has you draw a card. Repeat this
//! process two more times.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Development
static ELEMENTAL: CardDef = Token::ElementalToken.card();

// A shuffle follows, so the order the cards are put on top does not matter.
const RESEARCH: Effect = sequence(&[
    do_times(&Amount::Fixed(4), &wish_onto_library()),
    shuffle(you()),
]);

const ELEMENTAL_TOKEN: Effect = create_tokens(you(), &ELEMENTAL, 1);

const DEVELOP: Effect = first_willing(Players::EachOpponent, &draw(you(), 1), &ELEMENTAL_TOKEN);

const DEVELOPMENT: Effect = do_times(&Amount::Fixed(3), &DEVELOP);

pub static CARD: CardDef = card_with_shape(
    Card::ResearchDevelopment,
    PrintedShape::Research,
    &[
        Printed::Research.abilities(&[Ability::spell().effect(&RESEARCH)]),
        Printed::Development.abilities(&[Ability::spell().effect(&DEVELOPMENT)]),
    ],
)
.creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
