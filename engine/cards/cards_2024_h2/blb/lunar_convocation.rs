// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Convocation {W}{B}
//! Enchantment
//!
//! At the beginning of your end step, if you gained life this turn, each opponent loses 1 life.
//! At the beginning of your end step, if you gained and lost life this turn, create a 1/1 black Bat
//! creature token with flying.
//! {1}{B}, Pay 2 life: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LunarConvocation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::GainedLifeThisTurn(Players::You))
            .effect(&lose_life(each_opponent(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::All(&[
                Condition::GainedLifeThisTurn(Players::You),
                Condition::LostLifeThisTurn(Players::You),
            ]))
            .effect(&create_tokens(you(), &BAT, 1)),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::Life(2)])).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&BAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
