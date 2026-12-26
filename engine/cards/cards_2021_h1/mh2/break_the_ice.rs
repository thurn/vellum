// Generated from the card store by `just card header`: notes go below the end marker.
//! Break the Ice {B}{B}
//! Sorcery
//!
//! Destroy target land that is snow or could produce {C}.
//! Overload {4}{B}{B} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_OR_COLORLESS_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::AnyOf(&[
        Filter::Supertypes(Supertypes::SNOW),
        Filter::CouldProduceColorless,
    ]),
]);

pub static CARD: CardDef = Printed::BreakTheIce
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                SNOW_OR_COLORLESS_LAND,
            ))
            .effect(&destroy(target())),
        Ability::spell().effect(&destroy(permanents(SNOW_OR_COLORLESS_LAND))),
    ])
    .casting(&[CastingOption::overload(mana("{4}{B}{B}"), 1)])
    .card();
