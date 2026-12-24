// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Ravager {2}{R}
//! Creature — Elemental, 0/4
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread e6c73acd53bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenRavager
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
