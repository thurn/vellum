// Generated from the card store by `just card header`: notes go below the end marker.
//! Ursapine {3}{G}{G}
//! Creature — Beast, 3/3
//!
//! {G}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 2a06df7c2c40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ursapine
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
