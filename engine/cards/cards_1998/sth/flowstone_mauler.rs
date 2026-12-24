// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Mauler {4}{R}{R}
//! Creature — Beast, 4/5
//!
//! Trample
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 9e181d15af14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneMauler
    .keywords(Keywords::TRAMPLE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
