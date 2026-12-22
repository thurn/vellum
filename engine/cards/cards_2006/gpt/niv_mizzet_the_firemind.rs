// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, the Firemind {2}{U}{U}{R}{R}
//! Legendary Creature — Dragon Wizard, 4/4
//!
//! Flying
//! Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.
//! {T}: Draw a card.
// End of the generated card header.
// Phase draft d41b87978583: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetTheFiremind
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::TAP).effect(&draw(you(), 1)),
    ])
    .card();
