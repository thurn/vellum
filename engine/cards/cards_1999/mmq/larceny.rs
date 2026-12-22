// Generated from the card store by `just card header`: notes go below the end marker.
//! Larceny {3}{B}{B}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft 3f315039c1e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Larceny
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&discard(that_player(), 1))])
    .card();
