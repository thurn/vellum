// Generated from the card store by `just card header`: notes go below the end marker.
//! Horribly Awry {1}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Counter target creature spell with mana value 4 or less. If that spell is countered this way,
//! exile it instead of putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorriblyAwry
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[creature(), mana_value_at_most(4)]),
        ))
        .effect(&counter_and_exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
