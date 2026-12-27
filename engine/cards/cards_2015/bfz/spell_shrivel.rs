// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Shrivel {2}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Counter target spell unless its controller pays {4}. If that spell is countered this way, exile
//! it instead of putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellShrivel
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell().target(&TargetSpec::spell()).effect(
        &unless_its_controller_pays(&counter_and_exile(target()), ManaCost::generic(4)),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
