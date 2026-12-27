// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrickery {R}
//! Instant
//!
//! Electrickery deals 1 damage to target creature you don't control.
//! Overload {1}{R} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::Electrickery
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(FILTER)),
            amount: Amount::Fixed(1),
        }),
    ])
    .casting(&[CastingOption::overload(mana("{1}{R}"), 1)])
    .card();
