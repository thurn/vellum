// Generated from the card store by `just card header`: notes go below the end marker.
//! Sami, Ship's Engineer {2}{R}{W}
//! Legendary Creature — Human Artificer, 2/4
//!
//! At the beginning of your end step, if you control two or more tapped creatures, create a tapped
//! 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Sami, Ship's Engineer
static ROBOT: CardDef = Token::RobotTokenC22.card();

/// "You control two or more tapped creatures".
const TWO_TAPPED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::SamiShipsEngineer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&TWO_TAPPED)
            .effect(&create_tapped_tokens(you(), &ROBOT, 1)),
    ])
    .card()
    .creating(&[&ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
