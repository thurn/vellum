// Generated from the card store by `just card header`: notes go below the end marker.
//! Requiting Hex {B}
//! Instant
//!
//! As an additional cost to cast this spell, you may blight 1. (You may put a -1/-1 counter on a
//! creature you control.)
//! Destroy target creature with mana value 2 or less. If this spell's additional cost was paid, you
//! gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RequitingHex
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::blight(1)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            mana_value_at_most(2),
        ])))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Paid(CastingKind::Additional),
                &gain_life(you(), 2),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
