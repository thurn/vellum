// Generated from the card store by `just card header`: notes go below the end marker.
//! Fable of Wolf and Owl {3}{G/U}{G/U}{G/U}
//! Enchantment
//!
//! Whenever you cast a green spell, you may create a 2/2 green Wolf creature token.
//! Whenever you cast a blue spell, you may create a 1/1 blue Bird creature token with flying.
// End of the generated card header.
// Phase draft 83494fb30f6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Fable of Wolf and Owl
static WOLF: CardDef = Token::WolfToken.card();
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FableOfWolfAndOwl
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)))
            .effect(&may(you(), &create_tokens(you(), &WOLF, 1))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .effect(&may(you(), &create_tokens(you(), &BIRD, 1))),
    ])
    .card()
    .creating(&[&WOLF, &BIRD]);
