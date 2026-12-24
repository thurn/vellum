// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, the Firemind {2}{U}{U}{R}{R}
//! Legendary Creature — Dragon Wizard, 4/4
//!
//! Flying
//! Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.
//! {T}: Draw a card.
// End of the generated card header.
// Provisional (unread d41b87978583, rulings, ui): `just set debt` says what is left to settle.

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
