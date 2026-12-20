// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Drake {3}{R}
//! Creature — Drake, 2/2
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Phase draft ff5bf0d0f93a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
