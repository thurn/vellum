// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Charge {1}{U}
//! Enchantment
//!
//! {1}{U}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread cd88cde1b4cf, rulings, ui): `just set debt` says what is left to settle.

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
