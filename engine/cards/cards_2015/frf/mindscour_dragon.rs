// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindscour Dragon {4}{U}{U}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to an opponent, target player mills four cards.
// End of the generated card header.
// Phase draft 3405b1c70f25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::MindscourDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(Subject::This, Dealing::Combat, DealtTo::Player)
            .whose(Players::EachOpponent),
    )
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 4))])
    .card();
