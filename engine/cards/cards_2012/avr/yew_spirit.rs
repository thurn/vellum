// Generated from the card store by `just card header`: notes go below the end marker.
//! Yew Spirit {4}{G}
//! Creature — Spirit Treefolk, 3/3
//!
//! {2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power.
// End of the generated card header.
// Provisional (unread f574e3404d56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YewSpirit
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}{G}")))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
