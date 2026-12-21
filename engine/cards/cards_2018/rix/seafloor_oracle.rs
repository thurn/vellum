// Generated from the card store by `just card header`: notes go below the end marker.
//! Seafloor Oracle {2}{U}{U}
//! Creature — Merfolk Wizard, 2/3
//!
//! Whenever a Merfolk you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Phase draft 66ccb4785b23: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SeafloorOracle
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Subtype(Subtype::Merfolk),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&draw(you(), 1))])
    .card();
