// Generated from the card store by `just card header`: notes go below the end marker.
//! Patrician's Scorn {3}{W}
//! Instant
//!
//! If you've cast another white spell this turn, you may cast this spell without paying its mana
//! cost.
//! Destroy all enchantments.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatriciansScorn
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .casting(&[CastingOption::alternative_if(
        &Condition::CastAnother(&Filter::Colors(Colors::WHITE)),
        mana("{0}"),
        &[],
    )])
    .card();
