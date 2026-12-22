// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Dracogenius {2}{U}{U}{R}{R}
//! Legendary Creature — Dragon Wizard, 5/5
//!
//! Flying
//! Whenever Niv-Mizzet deals damage to a player, you may draw a card.
//! {U}{R}: Niv-Mizzet deals 1 damage to any target.
// End of the generated card header.
// Phase draft 5e2971284b77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetDracogenius
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&may(you(), &draw(you(), 1))),
        Ability::activated(Cost::mana(mana("{U}{R}")))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
