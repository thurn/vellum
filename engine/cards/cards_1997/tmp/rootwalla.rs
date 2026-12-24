// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwalla {2}{G}
//! Creature — Lizard, 2/2
//!
//! {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 56508cca4fc3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rootwalla
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
