// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Crusher {3}{R}{R}
//! Creature — Beast, 4/4
//!
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 2107b3671643, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneCrusher
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
