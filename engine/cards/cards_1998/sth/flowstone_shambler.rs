// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Shambler {2}{R}
//! Creature — Beast, 2/2
//!
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 76cc4e49e64e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneShambler
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
