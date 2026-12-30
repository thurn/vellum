// Generated from the card store by `just card header`: notes go below the end marker.
//! Jilt {1}{U}
//! Instant
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! Return target creature to its owner's hand. If this spell was kicked, it deals 2 damage to
//! another target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jilt
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature()
                .distinct()
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &Effect::DealDamage {
                    to: Recipients::Permanents(nth_target(1)),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
