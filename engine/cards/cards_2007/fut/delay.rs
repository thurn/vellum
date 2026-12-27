// Generated from the card store by `just card header`: notes go below the end marker.
//! Delay {1}{U}
//! Instant
//!
//! Counter target spell. If the spell is countered this way, exile it with three time counters on
//! it instead of putting it into its owner's graveyard. If it doesn't have suspend, it gains
//! suspend. (At the beginning of its owner's upkeep, they remove a time counter. When the last is
//! removed, they may play it without paying its mana cost. If it's a creature, it has haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Delay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter_and_exile(target()),
            add_counters(those(), CounterKind::Time, 3),
            Effect::Keyword(&KeywordEffect::GainSuspend(those())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
