// Generated from the card store by `just card header`: notes go below the end marker.
//! Akim, the Soaring Wind {2}{U}{R}{W}
//! Legendary Creature — Bird Dinosaur, 3/4
//!
//! Flying
//! Whenever you create one or more tokens for the first time each turn, create a 1/1 white Bird
//! creature token with flying.
//! {3}{U}{R}{W}: Creature tokens you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AkimTheSoaringWind
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::creates_tokens(Players::You, Filter::Any))
            .first_time_each_turn()
            .effect(&create_tokens(you(), &BIRD, 1)),
        Ability::activated(Cost::mana(mana("{3}{U}{R}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&BIRD]);
