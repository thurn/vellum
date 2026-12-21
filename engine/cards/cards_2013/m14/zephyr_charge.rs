// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Charge {1}{U}
//! Enchantment
//!
//! {1}{U}: Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft cd88cde1b4cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrCharge
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
