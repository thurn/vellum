// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonmaster Outcast {R}
//! Creature — Human Shaman, 1/1
//!
//! At the beginning of your upkeep, if you control six or more lands, create a 5/5 red Dragon
//! creature token with flying.
// End of the generated card header.
// Phase draft 227bb14c1877: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dragonmaster Outcast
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
