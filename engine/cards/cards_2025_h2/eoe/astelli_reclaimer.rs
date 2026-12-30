// Generated from the card store by `just card header`: notes go below the end marker.
//! Astelli Reclaimer {3}{W}{W}
//! Creature — Angel Warrior, 5/4
//!
//! Flying
//! When this creature enters, return target noncreature, nonland permanent card with mana value X
//! or less from your graveyard to the battlefield, where X is the amount of mana spent to cast this
//! creature.
//! Warp {2}{W}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Noncreature, nonland permanent card with mana value X or less from your graveyard", X
/// being the mana spent to cast this creature.
const AS_SPENT: Amount = Amount::Paid(PaidAmount::ManaSpent(Objects::This));

const RETURNED: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    Filter::Types(Types::PERMANENT),
    noncreature(),
    nonland(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&AS_SPENT),
    ),
    yours(),
]));

pub static CARD: CardDef = Printed::AstelliReclaimer
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::warp(mana("{2}{W}"))])
    .abilities(&[when_enters(&return_to_battlefield(target())).target(&RETURNED)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
