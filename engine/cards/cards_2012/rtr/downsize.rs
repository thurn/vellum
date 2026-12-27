// Generated from the card store by `just card header`: notes go below the end marker.
//! Downsize {U}
//! Instant
//!
//! Target creature you don't control gets -4/-0 until end of turn.
//! Overload {2}{U} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::Downsize
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            )),
        Ability::spell().effect(&modify(
            permanents(FILTER),
            &[Modification::ModifyPt(-4, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{2}{U}"), 1)])
    .card();
