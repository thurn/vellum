// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonspine Whip {B}{R}
//! Artifact — Equipment
//!
//! {X}: Equipped creature gets +X/+0 until end of turn.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonspineWhip
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();
