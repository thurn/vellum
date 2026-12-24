// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonmaster Outcast {R}
//! Creature — Human Shaman, 1/1
//!
//! At the beginning of your upkeep, if you control six or more lands, create a 5/5 red Dragon
//! creature token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DragonmasterOutcast
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
