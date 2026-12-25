// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporary Lockdown {1}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, exile each nonland permanent with mana value 2 or less until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporaryLockdown
    .abilities(&[when_enters(&exile_until_this_leaves(permanents(
        Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            mana_value_at_most(2),
        ]),
    )))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
