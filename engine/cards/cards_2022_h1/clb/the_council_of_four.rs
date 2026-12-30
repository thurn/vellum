// Generated from the card store by `just card header`: notes go below the end marker.
//! The Council of Four {3}{W}{U}
//! Legendary Creature — Human Noble, 0/8
//!
//! Whenever a player draws their second card during their turn, you draw a card.
//! Whenever a player casts their second spell during their turn, you create a 2/2 white Knight
//! creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.card();

pub static CARD: CardDef = Printed::TheCouncilOfFour
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::EachPlayer, 2) })
            .triggers_while(&Condition::TurnOf(Players::ThatPlayer))
            .effect(&draw(you(), 1)),
        Ability::triggered(
            &const { Trigger::casts(each_player(), Filter::Any).numbered(CastNumber::ByCaster(2)) },
        )
        .triggers_while(&Condition::TurnOf(Players::ThatPlayer))
        .effect(&create_tokens(you(), &KNIGHT, 1)),
    ])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
