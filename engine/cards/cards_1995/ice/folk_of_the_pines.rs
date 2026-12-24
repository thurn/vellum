// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk of the Pines {4}{G}
//! Creature — Dryad, 2/5
//!
//! {1}{G}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b8149577ad91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkOfThePines
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
