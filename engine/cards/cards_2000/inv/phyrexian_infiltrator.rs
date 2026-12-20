// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Infiltrator {2}{B}
//! Creature — Phyrexian Minion, 2/2
//!
//! {2}{U}{U}: Exchange control of this creature and target creature. (This effect lasts
//! indefinitely.)
// End of the generated card header.
// Phase draft 4cf9fd4d29cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianInfiltrator
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}{U}")))
        .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
        .effect(&exchange_control(this(), nth_target(0)))])
    .card();
