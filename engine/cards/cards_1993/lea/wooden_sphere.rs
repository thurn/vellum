// Generated from the card store by `just card header`: notes go below the end marker.
//! Wooden Sphere {1}
//! Artifact
//!
//! Whenever a player casts a green spell, you may pay {1}. If you do, you gain 1 life.
// End of the generated card header.
// Provisional (unread ef150f86bd35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodenSphere
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::GREEN),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &gain_life(you(), 1)),
    ]))])
    .card();
