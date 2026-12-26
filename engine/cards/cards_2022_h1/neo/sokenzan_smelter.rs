// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokenzan Smelter {1}{R}
//! Creature — Goblin Artificer, 2/2
//!
//! At the beginning of combat on your turn, you may pay {1} and sacrifice an artifact. If you do,
//! create a 3/1 red Construct artifact creature token with haste.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sokenzan Smelter
static CONSTRUCT: CardDef = Token::ConstructToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::SokenzanSmelter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        mana("{1}"),
                        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
                    ),
                ),
                if_then(if_you_do(), &create_tokens(you(), &CONSTRUCT, 1)),
            ]),
        ),
    ])
    .card()
    .creating(&[&CONSTRUCT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
