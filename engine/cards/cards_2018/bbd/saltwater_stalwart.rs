// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltwater Stalwart {3}{U}
//! Creature — Merfolk Warrior, 2/4
//!
//! Whenever this creature deals damage to an opponent, target player draws a card.
// End of the generated card header.
// Provisional (unread 4680922bf722, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltwaterStalwart
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 1))])
    .card();
