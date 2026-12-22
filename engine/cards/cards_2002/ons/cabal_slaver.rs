// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Slaver {2}{B}
//! Creature — Human Cleric, 2/1
//!
//! Whenever a Goblin deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Phase draft ecd014f94a27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CabalSlaver
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::Subtype(Subtype::Goblin)),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&discard(that_player(), 1))])
    .card();
