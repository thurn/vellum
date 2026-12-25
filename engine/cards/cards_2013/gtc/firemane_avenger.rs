// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemane Avenger {2}{R}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Battalion — Whenever this creature and at least two other creatures attack, this creature deals
//! 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Provisional (unread 434bed159a33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremaneAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
