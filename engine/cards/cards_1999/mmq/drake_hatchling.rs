// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Hatchling {2}{U}
//! Creature — Drake, 1/3
//!
//! Flying
//! {U}: This creature gets +1/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread e595c4b3cdca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeHatchling
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
