// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Giant {2}{R}{R}
//! Creature — Giant, 3/3
//!
//! {R}: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 640d9b3c9582, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneGiant
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
