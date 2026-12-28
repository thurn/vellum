// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Kraken {4}{G}{G}{G}
//! Creature — Plant Kraken, 6/6
//!
//! At the beginning of each player's upkeep, you create a 3/3 green Forest Tentacle land creature
//! token. (It has "{T}: Add {G}." It's affected by summoning sickness until your next turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Verdant Kraken
static FOREST_TENTACLE: CardDef = Token::ForestTentacleToken.card();

pub static CARD: CardDef = Printed::VerdantKraken
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &FOREST_TENTACLE, 1)),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&FOREST_TENTACLE]);
