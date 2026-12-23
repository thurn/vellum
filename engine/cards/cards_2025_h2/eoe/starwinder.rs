// Generated from the card store by `just card header`: notes go below the end marker.
//! Starwinder {5}{U}{U}
//! Creature — Leviathan, 7/7
//!
//! Whenever a creature you control deals combat damage to a player, you may draw that many cards.
//! Warp {2}{U}{U} (You may cast this card from your hand for its warp cost. Exile this creature at
//! the beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft 00020e678c1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Starwinder
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&may(
        you(),
        &Effect::Draw {
            player: you(),
            count: Amount::Carried,
        },
    ))])
    .casting(&[CastingOption::warp(mana("{2}{U}{U}"))])
    .card();
