// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Gnawbone {5}{G}{G}
//! Legendary Creature — Dragon, 7/7
//!
//! Flying
//! Whenever a creature you control deals combat damage to a player, create that many Treasure
//! tokens.
// End of the generated card header.
// Provisional (unread d00364d12e9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::OldGnawbone
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&create_tokens_arriving(
        you(),
        &TREASURE,
        Amount::Carried,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&TREASURE]);
