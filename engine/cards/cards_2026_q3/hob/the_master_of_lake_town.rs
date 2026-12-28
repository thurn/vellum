// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master of Lake-town {1}{B}{B}
//! Legendary Creature — Human Advisor, 3/2
//!
//! Deathtouch
//! Whenever a player loses life, that player mills that many cards. (Damage causes loss of life.)
//! When The Master of Lake-town dies, draw a card for each graveyard with seven or more cards in
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMasterOfLakeTown
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&const { Trigger::loses_life(each_player()) }).effect(&Effect::Mill {
            player: that_player(),
            count: Amount::Carried,
        }),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::PlayersWho(
                Players::EachPlayer,
                &Condition::Compare(
                    Amount::Count(&graveyard_of(&Players::You)),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
            ),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
