// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Kavu {2}{R}
//! Creature — Kavu, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread e0191c4ce351, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneKavu
    .keywords(Keywords::MENACE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
