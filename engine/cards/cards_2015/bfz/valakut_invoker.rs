// Generated from the card store by `just card header`: notes go below the end marker.
//! Valakut Invoker {2}{R}
//! Creature — Human Shaman, 2/3
//!
//! {8}: This creature deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread ccd9e3bcd244, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValakutInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
