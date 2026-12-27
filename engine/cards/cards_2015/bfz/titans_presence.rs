// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan's Presence {3}
//! Instant
//!
//! As an additional cost to cast this spell, reveal a colorless creature card from your hand.
//! Exile target creature if its power is less than or equal to the revealed card's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitansPresence
    .additional_cost(&[CostPart::reveal(Filter::All(&[
        creature(),
        Filter::Colorless,
    ]))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Power(Objects::Paid(CostAction::Reveal)),
            ),
            &exile(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
