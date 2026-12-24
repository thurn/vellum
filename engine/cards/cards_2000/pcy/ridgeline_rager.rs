// Generated from the card store by `just card header`: notes go below the end marker.
//! Ridgeline Rager {2}{R}
//! Creature — Beast, 1/2
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 0eea4ee8d72c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidgelineRager
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
