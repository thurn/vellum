// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemane Avenger {2}{R}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Battalion — Whenever this creature and at least two other creatures attack, this creature deals
//! 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Provisional (unread 99c6c804a633, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremaneAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .card();
