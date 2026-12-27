// Generated from the card store by `just card header`: notes go below the end marker.
//! Blustersquall {U}
//! Instant
//!
//! Tap target creature you don't control.
//! Overload {3}{U} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::Blustersquall
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&Effect::Tap(target())),
        Ability::spell().effect(&Effect::Tap(permanents(FILTER))),
    ])
    .casting(&[CastingOption::overload(mana("{3}{U}"), 1)])
    .card();
