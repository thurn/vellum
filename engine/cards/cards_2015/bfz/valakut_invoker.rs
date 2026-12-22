// Generated from the card store by `just card header`: notes go below the end marker.
//! Valakut Invoker {2}{R}
//! Creature — Human Shaman, 2/3
//!
//! {8}: This creature deals 3 damage to any target.
// End of the generated card header.
// Phase draft ccd9e3bcd244: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValakutInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
