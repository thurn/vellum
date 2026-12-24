// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Drake {3}{R}
//! Creature — Drake, 2/2
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread ff5bf0d0f93a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
