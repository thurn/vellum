// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraul Warrior {1}{G}
//! Creature — Insect Warrior, 2/2
//!
//! {5}{G}: This creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (unread 55945ac2fc06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraulWarrior
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
