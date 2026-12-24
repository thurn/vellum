// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraven's Cats {1}{G}
//! Creature — Cat Villain, 2/2
//!
//! {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread f315b35a83d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KravensCats
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
