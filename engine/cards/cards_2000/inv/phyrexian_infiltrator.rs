// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Infiltrator {2}{B}
//! Creature — Phyrexian Minion, 2/2
//!
//! {2}{U}{U}: Exchange control of this creature and target creature. (This effect lasts
//! indefinitely.)
// End of the generated card header.
// Provisional (unread 4cf9fd4d29cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianInfiltrator
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}{U}")))
        .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
        .effect(&exchange_control(this(), nth_target(0)))])
    .card();
