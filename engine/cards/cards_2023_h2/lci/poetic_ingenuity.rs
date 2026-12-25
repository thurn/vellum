// Generated from the card store by `just card header`: notes go below the end marker.
//! Poetic Ingenuity {2}{R}
//! Enchantment
//!
//! Whenever one or more Dinosaurs you control attack, create that many Treasure tokens.
//! Whenever you cast an artifact spell, create a 3/1 red Dinosaur creature token. This ability
//! triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
// Token printings as made by: Poetic Ingenuity
static DINOSAUR: CardDef = Token::DinosaurTokenR.card();

pub static CARD: CardDef = Printed::PoeticIngenuity
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Dinosaur),
            Declared::ANY,
        ))
        .effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            carried(),
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &DINOSAUR, 1)),
    ])
    .card()
    .creating(&[&TREASURE, &DINOSAUR]);
