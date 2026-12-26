// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in the Loch {U}{B}
//! Instant
//!
//! Choose one —
//! • Counter target spell with mana value less than or equal to the number of cards in its
//! controller's graveyard.
//! • Destroy target creature with mana value less than or equal to the number of cards in its
//! controller's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "With mana value less than or equal to the number of cards in its controller's graveyard".
const WITHIN_GRAVEYARD: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::AtMost,
    StatValue::ControllerGraveyardCount,
);

pub static CARD: CardDef = Printed::DrownInTheLoch
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(TargetKind::Spell, WITHIN_GRAVEYARD)],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                WITHIN_GRAVEYARD,
            ]))],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
