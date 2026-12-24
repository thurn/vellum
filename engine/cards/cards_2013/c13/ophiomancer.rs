// Generated from the card store by `just card header`: notes go below the end marker.
//! Ophiomancer {2}{B}
//! Creature — Human Shaman, 2/2
//!
//! At the beginning of each upkeep, if you control no Snakes, create a 1/1 black Snake creature
//! token with deathtouch.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ophiomancer
static SNAKE: CardDef = Token::SnakeToken.keywords(Keywords::DEATHTOUCH).card();

pub static CARD: CardDef = Printed::Ophiomancer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Snake),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&create_tokens(you(), &SNAKE, 1)),
    ])
    .card()
    .creating(&[&SNAKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
