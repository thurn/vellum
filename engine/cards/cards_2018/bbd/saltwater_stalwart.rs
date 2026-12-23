// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltwater Stalwart {3}{U}
//! Creature — Merfolk Warrior, 2/4
//!
//! Whenever this creature deals damage to an opponent, target player draws a card.
// End of the generated card header.
// Phase draft 4680922bf722: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltwaterStalwart
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 1))])
    .card();
