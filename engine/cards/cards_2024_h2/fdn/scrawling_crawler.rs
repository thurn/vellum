// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrawling Crawler {3}
//! Artifact Creature — Phyrexian Construct, 3/2
//!
//! At the beginning of your upkeep, each player draws a card.
//! Whenever an opponent draws a card, that player loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrawlingCrawler
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&draw(each_player(), 1)),
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&lose_life(that_player(), 1)),
    ])
    .card();
